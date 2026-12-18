use anyhow::anyhow;
use dioxus::prelude::*;
use ged_io::types::event::Event;
use ged_io::types::individual::gender::GenderType;
use ged_io::types::individual::Individual;
use ged_io::types::GedcomData;
use std::collections::BTreeSet;

use crate::components::person::{DateLieu, Individu, NomComplet};
use crate::date::{age, traduire_date, Age, DateParts};
use crate::full_name::{nom_complet, NameParts};
use crate::notes::concat_notes;
use crate::place::{interpreter_lieu, PlaceParts};
use crate::Adoption;
use crate::ERRORS;

// Structure de données utile pour l'affichage des personnes. TODO: usage à généraliser
#[derive(Clone, Default, PartialEq)]
struct Person {
    xref: String,
    gender_type: Option<GenderType>,
    full_name: NameParts,
    birth_date: DateParts,
    birth_place: PlaceParts,
    death_date: DateParts,
    death_place: PlaceParts,
}

impl Person {
    fn from_individual(individual: &Individual, data: &GedcomData) -> Option<Self> {
        if let Some(ref xref) = individual.xref {
            let mut birth_date = DateParts::default();
            let mut birth_place = PlaceParts::default();
            let mut death_date = DateParts::default();
            let mut death_place = PlaceParts::default();
            if let Some(details) = individual.birth() {
                if let Some(date) = details.date.as_ref() {
                    if let Some(value) = date.value.as_ref() {
                        if !value.is_empty() {
                            birth_date = traduire_date(value);
                        }
                    }
                }
                if let Some(place) = details.place.as_ref() {
                    if let Some(value) = place.value.as_ref() {
                        if !value.is_empty() {
                            birth_place = interpreter_lieu(value);
                        }
                    }
                }
            }
            if let Some(details) = individual.death() {
                if let Some(date) = details.date.as_ref() {
                    if let Some(value) = date.value.as_ref() {
                        if !value.is_empty() {
                            death_date = traduire_date(value);
                        }
                    }
                }
                if let Some(place) = details.place.as_ref() {
                    if let Some(value) = place.value.as_ref() {
                        if !value.is_empty() {
                            death_place = interpreter_lieu(value);
                        }
                    }
                }
            }
            let gender_type = individual.sex.as_ref().map(|gender| gender.value.clone());
            Some(Person {
                xref: xref.clone(),
                gender_type,
                full_name: nom_complet(xref, data),
                birth_date,
                birth_place,
                death_date,
                death_place,
            })
        } else {
            None
        }
    }
}

// Affiche une liste d'enfants
#[component]
fn Enfants(libelle: &'static str, enfants: Vec<Person>) -> Element {
    rsx! {
        if !enfants.is_empty() {
            // Grille avec colonnes inégalitaires
            div { class: "mt-2 grid grid-cols-[40fr_60fr] gap-x-1.5 gap-y-1 justify-items-left",
                // Utilisation de border plutôt que underline pour que le trait se prolonge sous toute la case
                // (et pas juste sous le texte)
                div { class: "text-gray-600 border-b border-gray-600", {libelle} }
                div { class: "text-gray-600 border-b border-gray-600", "Dates et lieux" }
                for enfant in enfants {
                    div { class: "row-span-2",
                        if enfant.gender_type == Some(GenderType::Male) {
                            span { class: "text-emerald-700 mr-1", "\u{2642}" }
                        }
                        if enfant.gender_type == Some(GenderType::Female) {
                            span { class: "text-pink-500 mr-1", "\u{2640}" }
                        }
                        a {
                            class: "hover:underline hover:decoration-dotted rounded-lg",
                            // Si on est en train de générer un arbre de descendance alors le lien peut être :
                            // - manquant (le descendant ne s'est pas marié)
                            // - multiple (le descendant s'est marié plusieurs fois)
                            // Si on génère un arbre d'ascendance alors ces cas particuliers ne se produisent pas
                            // car on ne s'intéresse qu'au seul foyer dans lequel il est né
                            href: "#{enfant.xref}",
                            NomComplet { parts: enfant.full_name }
                        }
                    }
                    div {
                        DateLieu {
                            event: "\u{002A}",
                            feminine: "",
                            date: enfant.birth_date,
                            age: Age::default(),
                            place_parts: enfant.birth_place,
                            notes: vec![],
                        }
                    }
                    div { class: "-mt-1.5",
                        DateLieu {
                            event: "\u{2020}",
                            feminine: "",
                            date: enfant.death_date,
                            age: Age::default(),
                            place_parts: enfant.death_place,
                            notes: vec![],
                        }
                    }
                }
            }
        }
    }
}

#[component]
// Composant pour afficher l'entête d'une famille
fn EnteteFamille(xref: String, husband_birth: DateParts, wife_birth: DateParts) -> Element {
    let data = use_context::<Store<GedcomData>>();
    let data = data.read();
    let mut marriage = DateParts::default();
    let mut marriage_place = PlaceParts::default();
    let mut marriage_notes = Vec::new();
    let mut marriage_icon = false;
    if let Some(family) = data.find_family(&xref) {
        for detail in family.events.iter() {
            if detail.event == Event::Marriage {
                // L'icone n'est pas affichée si on a ni la date ni le lieu du mariage
                if let Some(date) = detail.date.as_ref() {
                    if let Some(value) = date.value.as_ref() {
                        if !value.is_empty() {
                            marriage = traduire_date(value);
                            marriage_notes = concat_notes(&detail.notes);
                            marriage_icon = true;
                        }
                    }
                }
                if let Some(place) = detail.place.as_ref() {
                    if let Some(value) = place.value.as_ref() {
                        if !value.is_empty() {
                            marriage_place = interpreter_lieu(value);
                            marriage_icon = true;
                        }
                    }
                }
            }
            // TODO: Ajouter un éventuel divorce
        }
    }
    // Ages des époux lors du mariage.
    // Suppression de l'éventuel préfixe "à" (par contre on garde "vers")
    let mut husband_age = age(&husband_birth, &marriage);
    if let Some(age) = husband_age.age.strip_prefix("à ") {
        husband_age.age = age.to_string();
    }
    let mut wife_age = age(&wife_birth, &marriage);
    if let Some(age) = wife_age.age.strip_prefix("à ") {
        wife_age.age = age.to_string();
    }

    rsx! {
        div {
            div { class: "mt-0.5 mb-2 p-1 font-bold text-white bg-emerald-700 text-center",
                "Union et enfant(s)"
            }
            div {
                div { class: "float-left",
                    if marriage_icon {
                        svg { class: "mr-1 inline w-4 h-4",
                            r#use { href: "#marriage-icon" }
                        }
                    }
                }
                div {
                    DateLieu {
                        event: "Mariés",
                        feminine: "",
                        date: marriage,
                        age: Age::default(),
                        place_parts: marriage_place,
                        notes: marriage_notes,
                    }
                }
                span { class: "italic text-gray-600",
                    // Indication éventuelle de l'age
                    if !husband_age.error && !husband_age.age.is_empty() {
                        "Epoux {&husband_age.age}"
                    }
                    // Séparateur " - " si les ages des deux époux sont affichés
                    if !husband_age.error && !husband_age.age.is_empty() && !wife_age.error
                        && !wife_age.age.is_empty()
                    {
                        " - "
                    }
                    if !wife_age.error && !wife_age.age.is_empty() {
                        "Epouse {&wife_age.age}"
                    }
                }
            }
        }
    }
}

#[component]
// Composant pour afficher une famille
pub fn Famille(xref: String) -> Element {
    let data = use_context::<Store<GedcomData>>();
    let data = data.read();
    let mut husband_xref = String::new();
    let mut husband_birth = DateParts::default();
    let mut adopted_by_husband = BTreeSet::new();
    let mut wife_xref = String::new();
    let mut wife_birth = DateParts::default();
    let mut adopted_by_both = vec![];
    let moved_xref = xref.clone();
    let family = if let Some(family) = data.find_family(&moved_xref) {
        family
    } else {
        write_errors!(errors, {
            errors.insert(
                format!("Family xref {xref}"),
                anyhow!("Famille de la liste non trouvée"),
            );
        });
        return rsx! {};
    };

    // Recherche du mari et de la femme
    if let Some(xref) = &family.individual1 {
        husband_xref = xref.clone();
        if let Some(individual) = data.find_individual(&husband_xref.clone()) {
            if let Some(details) = individual.birth() {
                if let Some(date) = details.date.as_ref() {
                    if let Some(value) = date.value.as_ref() {
                        if !value.is_empty() {
                            husband_birth = traduire_date(value);
                        }
                    }
                }
            }
            adopted_by_husband = Adoption::adopter(xref).into_iter().collect();
        }
    }
    if let Some(xref) = &family.individual2 {
        wife_xref = xref.clone();
        if let Some(individual) = data.find_individual(&wife_xref.clone()) {
            if let Some(details) = individual.birth() {
                if let Some(date) = details.date.as_ref() {
                    if let Some(value) = date.value.as_ref() {
                        if !value.is_empty() {
                            wife_birth = traduire_date(value);
                        }
                    }
                }
            }
            adopted_by_both = Adoption::adopter(xref)
                .into_iter()
                .filter(|xref| adopted_by_husband.contains(xref))
                .collect();
        }
    }

    // Recherche des enfants de la famille
    let mut enfants = vec![];
    for individual in data.get_children(family) {
        if let Some(enfant) = Person::from_individual(individual, &data) {
            enfants.push(enfant);
        }
    }

    // Recherche des enfants adoptés par les 2 parents
    let mut enfants_adoptes = vec![];
    for xref in adopted_by_both {
        if let Some(individual) = data.find_individual(&xref) {
            if let Some(enfant) = Person::from_individual(individual, &data) {
                enfants_adoptes.push(enfant);
            }
        }
    }

    rsx! {
        div {
            id: xref.clone(),
            class: "grid grid-cols-[1fr_5fr_6fr_5fr] gap-2 justify-items-stretch",
            div { class: "bg-emerald-50" }
            div {
                Individu { xref: husband_xref }
            }
            div {
                EnteteFamille { xref: xref.clone(), husband_birth, wife_birth }
                Enfants { libelle: "Enfants", enfants }
                Enfants { libelle: "Enfants adoptés", enfants: enfants_adoptes }
            }
            div {
                Individu { xref: wife_xref }
            }
        }
    }
}
