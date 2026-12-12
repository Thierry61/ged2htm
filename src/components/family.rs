use anyhow::anyhow;
use dioxus::prelude::*;
use ged_io::types::event::Event;
use ged_io::types::GedcomData;

use crate::components::person::{DateLieu, Individu};
use crate::date::{age, Age, DateParts, traduire_date};
use crate::{ERRORS, MARRIAGE_PNG};
use crate::notes::concat_notes;
use crate::place::{interpreter_lieu, PlaceParts};

#[component]
// Composant pour afficher l'entête d'une famille
pub fn EnteteFamille(xref: String, husband_birth: DateParts, wife_birth: DateParts) -> Element {
    let data = use_context::<Store<GedcomData>>();
    let data = data.read();
    let mut marriage = DateParts::default();
    let mut marriage_place = PlaceParts::default();
    let mut marriage_notes = Vec::new();
    let mut marriage_icon = None;
    if let Some(family) = data.find_family(&xref) {
        for detail in family.events.iter() {
            if detail.event == Event::Marriage {
                marriage_icon = Some(&*MARRIAGE_PNG);
                if let Some(date) = detail.date.as_ref() {
                    if let Some(value) = date.value.as_ref() {
                        if !value.is_empty() {
                            marriage = traduire_date(value);
                            marriage_notes = concat_notes(&detail.notes);
                        }
                    }
                }
                if let Some(place) = detail.place.as_ref() {
                    if let Some(value) = place.value.as_ref() {
                        if !value.is_empty() {
                            marriage_place = interpreter_lieu(value);
                        }
                    }
                }
            }
            // TODO: idem pour divorce
        }
    }
    // Ages des époux lors du mariage.
    // Suprpression de l'éventuel préfixe "à" (par contre on garde "vers")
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
                    if let Some(marriage_icon) = marriage_icon {
                        img { class: "mx-2 inline", src: marriage_icon }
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
    let mut wife_xref = String::new();
    let mut wife_birth = DateParts::default();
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
        }
    }

    rsx! {
        div {
            id: xref.clone(),
            class: "grid grid-cols-13 gap-2 justify-items-stretch",
            div { class: "bg-emerald-50" }
            div { class: "col-span-4",
                Individu { xref: husband_xref }
            }
            div { class: "col-span-4",
                EnteteFamille { xref: xref.clone(), husband_birth, wife_birth }
            }
            div { class: "col-span-4",
                Individu { xref: wife_xref }
            }
        }
    }
}
