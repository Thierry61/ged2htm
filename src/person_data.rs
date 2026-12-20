use ged_io::types::individual::gender::GenderType;
use ged_io::types::individual::Individual;
use ged_io::types::GedcomData;

use crate::date::{traduire_date, DateParts};
use crate::full_name::{nom_complet, NameParts};
use crate::notes::concat_notes;
use crate::place::{interpreter_lieu, PlaceParts};

// Structure de données pour l'affichage des personnes
#[derive(Clone, Default, PartialEq)]
pub(crate) struct Person {
    pub(crate) xref: String,
    pub(crate) gender_type: Option<GenderType>,
    pub(crate) notes: Vec<String>,
    pub(crate) full_name: NameParts,
    pub(crate) birth_date: DateParts,
    pub(crate) birth_place: PlaceParts,
    pub(crate) birth_notes: Vec<String>,
    pub(crate) death_date: DateParts,
    pub(crate) death_place: PlaceParts,
    pub(crate) death_notes: Vec<String>,
}

impl Person {
    // Appelée sur un individu (le xref doit exister)
    pub(crate) fn from_xref_and_individual(
        xref: &str,
        individual: &Individual,
        data: &GedcomData,
        get_notes: bool,
    ) -> Self {
        let mut person = Person::default();
        if get_notes {
            person.notes = concat_notes(&individual.notes);
        }
        if let Some(details) = individual.birth() {
            if get_notes {
                person.birth_notes = concat_notes(&details.notes);
            }
            if let Some(date) = details.date.as_ref() {
                if let Some(value) = date.value.as_ref() {
                    if !value.is_empty() {
                        person.birth_date = traduire_date(value);
                    }
                }
            }
            if let Some(place) = details.place.as_ref() {
                if let Some(value) = place.value.as_ref() {
                    if !value.is_empty() {
                        person.birth_place = interpreter_lieu(value);
                    }
                }
            }
        }
        if let Some(details) = individual.death() {
            if get_notes {
                person.death_notes = concat_notes(&details.notes);
            }
            if let Some(date) = details.date.as_ref() {
                if let Some(value) = date.value.as_ref() {
                    if !value.is_empty() {
                        person.death_date = traduire_date(value);
                    }
                }
            }
            if let Some(place) = details.place.as_ref() {
                if let Some(value) = place.value.as_ref() {
                    if !value.is_empty() {
                        person.death_place = interpreter_lieu(value);
                    }
                }
            }
        }
        person.xref = xref.to_owned();
        person.full_name = nom_complet(xref, data);
        person.gender_type = individual.sex.as_ref().map(|gender| gender.value.clone());
        person
    }
    // Appelée pour les enfants d'une famille (un xref inexistant génère None)
    pub(crate) fn from_individual(
        individual: &Individual,
        data: &GedcomData,
        get_notes: bool,
    ) -> Option<Self> {
        individual
            .xref
            .as_ref()
            .map(|xref| Person::from_xref_and_individual(xref, individual, data, get_notes))
    }
}
