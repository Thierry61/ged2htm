use anyhow::anyhow;
use dioxus::prelude::*;
use ged_io::types::event::Event;
use ged_io::types::individual::gender::GenderType;
use ged_io::types::GedcomData;
use std::collections::BTreeSet;

use crate::components::person::{DateLieu, Individu, NomComplet, Notes};
use crate::date::{age, traduire_date, Age, DateParts};
use crate::event::{Ev, EvOrigin};
use crate::notes::concat_notes;
use crate::person_data::Person;
use crate::place::{interpreter_lieu, PlaceParts};
use crate::ERRORS;
use crate::{Adoption, FamilyOrIndividual};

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
    let ages = rsx! {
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
    };

    rsx! {
        div {
            div { class: "mt-0.5 mb-2 p-1 font-bold text-white bg-emerald-700 rounded-lg text-center",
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
                        ages,
                        notes: marriage_notes,
                    }
                }
            }
        }
    }
}

#[component]
// Composant pour afficher les détails d'un évènement individuel ou familial
fn EventCmp(ev: Ev) -> Element {
    rsx! {
        span {
            // Libellé
            {ev.label}
            // Lieu
            if !ev.place.place.is_empty() {
                // Préfixe du lieu
                span { class: "italic text-gray-400", " {ev.place.prefix} " }
                // Lieu (en rouge s'il y a eu une erreur)
                span { class: if ev.place.error { "error" }, {ev.place.place} }
            }
            // Notes
            Notes { notes: ev.notes }
        }
    }
}

#[component]
// Composant pour afficher une famille
pub(crate) fn Famille(wrapped_xref: FamilyOrIndividual) -> Element {
    let xref = match wrapped_xref {
        FamilyOrIndividual::Family(xref) => xref,
        // TODO: Implémenter ce cas en parcourant toutes les familles de l'individu
        FamilyOrIndividual::Individual(_) => return rsx! {},
    };
    let data = use_context::<Store<GedcomData>>();
    let data = data.read();
    let mut husband_xref = String::new();
    let mut husband_birth = DateParts::default();
    let mut adopted_by_husband = BTreeSet::new();
    let mut wife_xref = String::new();
    let mut wife_birth = DateParts::default();
    let mut adopted_by_both = vec![];
    let mut events = vec![];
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

    // Evénements familiaux
    events = Ev::get_family_events(family);

    // Recherche du mari et de la femme
    if let Some(xref) = &family.individual1 {
        husband_xref = xref.clone();
        if let Some(individual) = data.find_individual(&husband_xref.clone()) {
            // Ajout des évènements du mari
            events.extend(Ev::get_individual_events(EvOrigin::Husband, individual));
            // Date de naissance du mari (pour calculer son age lors du mariage)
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
            // Ajout des évènements de la femme
            events.extend(Ev::get_individual_events(EvOrigin::Wife, individual));
            // Date de naissance de la femme (pour calculer son age lors du mariage)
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

    // Ordonnancement des évènements par date
    events.sort_by_key(|ev| ev.date.date);

    // Recherche des enfants de la famille
    let mut enfants = vec![];
    for individual in data.get_children(family) {
        if let Some(enfant) = Person::from_individual(individual, &data, false) {
            enfants.push(enfant);
        }
    }

    // Recherche des enfants adoptés par les 2 parents
    let mut enfants_adoptes = vec![];
    for xref in adopted_by_both {
        if let Some(individual) = data.find_individual(&xref) {
            if let Some(enfant) = Person::from_individual(individual, &data, false) {
                enfants_adoptes.push(enfant);
            }
        }
    }

    rsx! {
        div {
            id: xref.clone(),
            class: "grid grid-cols-[104pt_12pt_50fr_50fr_50fr] justify-items-stretch break-before-page",
            div {}
            div {}
            div {
                Individu { xref: husband_xref }
            }
            div { class: "mx-2",
                EnteteFamille { xref: xref.clone(), husband_birth, wife_birth }
                Enfants { libelle: "Enfants", enfants }
                Enfants { libelle: "Enfants adoptés", enfants: enfants_adoptes }
            }
            div {
                Individu { xref: wife_xref }
            }
            if !events.is_empty() {
                div { class: "font-bold underline my-4 pr-6 text-end", "Ligne de vie" }
                div {}
                div { class: "font-bold underline my-4 pl-1", "Evènements de l'époux" }
                div { class: "font-bold underline my-4 pl-1", "Evénements familiaux" }
                div { class: "font-bold underline my-4 pl-1", "Evènements de l'épouse" }
            }
            for ev in events {
                div { class: "-my-2 border-r-1 border-dotted text-end",
                    div {
                        if !ev.date.date1.date.is_empty() {
                            // Préfixe de la date
                            span { class: "italic text-gray-400", "{ev.date.date1.prefix}" }
                            // Date (en rouge s'il y a eu une erreur)
                            span { class: if ev.date.error { "error" }, " {ev.date.date1.date} " }
                            // Cercle barré horizontalement
                            span { class: "relative inline-flex items-center justify-center px-1 translate-y-[1px]",
                                span { class: "w-3 h-3 rounded-full border border-solid translate-x-[8pt]" }
                                span { class: "absolute inset-x-0 top-1/2 border-t border-dotted" }
                            }
                            // Deuxième date (avec son propre préfixe) pour une date composée (BET ou FROM)
                            if let Some(ref date2) = ev.date.opt_date2 {
                                br {}
                                span { class: "italic text-gray-400", " {date2.prefix}" }
                                span { class: "pr-6", " {date2.date}" }
                            }
                        }
                    }
                }
                div { class: "border-t border-dotted" }
                div {
                    class: if ev.origin == EvOrigin::Husband { "bg-emerald-100 border-t-2 border-emerald-600 p-1 mb-3" },
                    class: if ev.origin == EvOrigin::Family || ev.origin == EvOrigin::Wife { "border-t-1 border-dotted" },
                    if ev.origin == EvOrigin::Husband {
                        EventCmp { ev: ev.clone() }
                    }
                }
                div {
                    class: if ev.origin == EvOrigin::Family { "bg-emerald-100 border-t-2 border-emerald-600 p-1 mb-3" },
                    class: if ev.origin == EvOrigin::Wife { "border-t-1 border-dotted" },
                    if ev.origin == EvOrigin::Family {
                        EventCmp { ev: ev.clone() }
                    }
                }
                div { class: if ev.origin == EvOrigin::Wife { "bg-emerald-100 border-t-2 border-emerald-600 p-1 mb-3" },
                    if ev.origin == EvOrigin::Wife {
                        EventCmp { ev: ev.clone() }
                    }
                }
            }
        }
    }
}
