use anyhow::anyhow;
use ged_io::types::event::detail::Detail;
use ged_io::types::event::Event;
use ged_io::types::family::Family;
use ged_io::types::individual::Individual;

use crate::date::{traduire_date, DateParts};
use crate::notes::concat_notes;
use crate::place::{interpreter_lieu, PlaceParts};
use crate::ERRORS;

// Origine d'un évènement (individu, époux, épouse, ou famille)
#[derive(Clone, Default, PartialEq)]
pub(crate) enum EvOrigin {
    // Evènement individuel mais dont on se préoccupe pas de l'origine.
    #[default]
    Individual,
    // Evènement de l'époux (placé à gauche de la ligne de vie)
    Husband,
    // Evènement de l'épouse (placé à droite de la ligne de vie)
    Wife,
    // Evènement de la famille (placé au milieu de la ligne de vie)
    Family,
}

// Structure de données pour un évènement pouvant être individuel ou familial.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct Ev {
    pub(crate) origin: EvOrigin,
    pub(crate) label: String,
    pub(crate) date: DateParts,
    pub(crate) place: PlaceParts,
    pub(crate) notes: Vec<String>,
}

impl Ev {
    // Traduction des évènements prédéfinis par GEDCOM ou Généanet
    // et récupération des autres évènements
    fn get_event_label(detail: &Detail) -> String {
        match &detail.event {
            Event::Adoption => "Adoption".to_string(),
            Event::AdultChristening => "Baptême adulte".to_string(),
            Event::Annulment => "Annulation de mariage".to_string(),
            Event::Baptism => "Baptême".to_string(),
            Event::BarMitzvah => "Bar-mitsva".to_string(),
            Event::BasMitzvah => "Bat-mitsva".to_string(),
            Event::Birth => "Naissance".to_string(),
            Event::Blessing => "Bénédiction".to_string(),
            Event::Burial => "Inhumation".to_string(),
            Event::Census => "Recensement".to_string(),
            Event::Christening => "Baptême chrétien".to_string(),
            Event::Confirmation => "Confirmation".to_string(),
            Event::Cremation => "Crémation".to_string(),
            Event::Death => "Décès".to_string(),
            Event::Divorce => "Divorce".to_string(),
            Event::DivorceFiled => "Demande de divorce".to_string(),
            Event::Emigration => "Émigration".to_string(),
            Event::Engagement => "Fiançailles".to_string(),
            Event::Event => {
                // Évènements prédéfinis par Geneanet hors tags natifs GEDCOM
                // (ils utilisent 1 EVEN / 2 TYPE à la place)
                if let Some(ref ev_type) = detail.event_type {
                    match ev_type.trim().to_lowercase().as_str() {
                        // --- Évènements familiaux ---
                        "residence" => "Résidence".to_string(),
                        "pacs" => "PACS".to_string(),
                        "unmarried" | "no marriage" => "Union libre / Relation".to_string(),
                        "no mention" => "Pas de mention d'union".to_string(),

                        // --- Évènements individuels ---
                        "accomplishment" => "Accomplissement".to_string(),
                        "acquisition" => "Acquisition".to_string(),
                        "award" | "distinction" => "Décoration / Récompense".to_string(),
                        "change name" => "Changement de nom".to_string(),
                        "circumcision" => "Circoncision".to_string(),
                        "degree" => "Diplôme".to_string(),
                        "election" => "Élection".to_string(),
                        "excommunication" => "Excommunication".to_string(),
                        "funeral" => "Obsèques / Funérailles".to_string(),
                        "hospitalization" => "Hospitalisation".to_string(),
                        "illness" => "Maladie".to_string(),
                        "membership" => "Membre d'une association".to_string(),
                        "military discharge" => "Démobilisation / Réforme".to_string(),
                        "military distinction" => "Décoration militaire".to_string(),
                        "military mobilization" => "Mobilisation militaire".to_string(),
                        "military promotion" => "Promotion militaire".to_string(),
                        "military service" => "Service militaire".to_string(),
                        "passenger list" => "Liste des passagers".to_string(),
                        "property sale" => "Vente d'un bien".to_string(),

                        // --- Évènements religieux (LDS / Mormons) ---
                        "baptism lds" => "Baptême (LDS)".to_string(),
                        "confirmation lds" => "Confirmation (LDS)".to_string(),
                        "endowment lds" => "Dotation (LDS)".to_string(),
                        "sealing child" => "Scellement aux parents (LDS)".to_string(),
                        "sealing spouse" => "Scellement au conjoint (LDS)".to_string(),

                        // --- Évènements personnalisés / non prédéfinis ---
                        _ => {
                            // On veut juste recenser ces évènements,
                            // on ne positionne pas de flag d'erreur et on ne les affiche pas en rouge.
                            write_errors!(errors, {
                                errors
                                    .insert(ev_type.to_string(), anyhow!("Evènement personnalisé"));
                            });
                            ev_type.clone()
                        }
                    }
                } else {
                    "Évènement inconnu".to_string()
                }
            }
            Event::FirstCommunion => "Première communion".to_string(),
            Event::Graduation => "Obtention d'un diplôme".to_string(),
            Event::Immigration => "Immigration".to_string(),
            Event::Marriage => "Mariage".to_string(),
            Event::MarriageBann => "Publication des bans".to_string(),
            Event::MarriageContract => "Contrat de mariage".to_string(),
            Event::MarriageLicense => "Autorisation de mariage".to_string(),
            Event::MarriageSettlement => "Convention matrimoniale".to_string(),
            Event::Naturalization => "Naturalisation".to_string(),
            Event::Ordination => "Ordination".to_string(),
            Event::Probate => "Homologation testamentaire".to_string(),
            Event::Residence => "Résidence".to_string(),
            Event::Retired => "Départ à la retraite".to_string(),
            Event::Separated => "Séparation".to_string(),
            Event::Will => "Testament".to_string(),
            Event::Other => "Autre évènement".to_string(),
            Event::SourceData(value) => value.clone(),
        }
    }
    fn from_detail(origin: EvOrigin, detail: &Detail) -> Option<Ev> {
        let mut ev = Ev {
            origin,
            label: Self::get_event_label(detail),
            // On ne duplique pas les notes du mariage, des naissances et des décès
            // déja affichées dans l'entête de la famille.
            notes: match detail.event {
                Event::Marriage | Event::Birth | Event::Death => vec![],
                _ => concat_notes(&detail.notes),
            },
            ..Default::default()
        };
        if let Some(ref date) = detail.date {
            if let Some(ref value) = date.value {
                if !value.is_empty() {
                    ev.date = traduire_date(value);
                }
            }
        }
        // On filtre les évènements non datés
        // (impossibles à positionner sur la ligne de vie)
        if ev.date.date1.date.is_empty() {
            return None;
        }
        if let Some(place) = detail.place.as_ref() {
            if let Some(ref value) = place.value {
                if !value.is_empty() {
                    ev.place = interpreter_lieu(value);
                }
            }
        }
        Some(ev)
    }
    pub(crate) fn get_individual_events(origin: EvOrigin, individual: &Individual) -> Vec<Self> {
        individual
            .events
            .iter()
            .filter_map(|detail| Self::from_detail(origin.clone(), detail))
            .collect()
    }
    pub(crate) fn get_family_events(family: &Family) -> Vec<Self> {
        family
            .events
            .iter()
            .filter_map(|detail| Self::from_detail(EvOrigin::Family, detail))
            .collect()
    }
}
