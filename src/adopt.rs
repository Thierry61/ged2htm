use crate::ERRORS;
use anyhow::anyhow;
use ged_io::types::event::Event;
use ged_io::types::individual::family_link::adopted::AdoptedByWhichParent;
use ged_io::types::individual::family_link::FamilyLinkType;
use ged_io::types::GedcomData;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

// Module recherchant les enfants adoptés.
// Dans l'export GED effectué depuis Geneanet, ceux-ci sont rattachés à un adoptant via
// une famille virtuelle référencée depuis l'enfant. Le lien est défini par les attributs
// suivants :
// - 1 ADOP
// - 2 FAMC @Fnnn@
// - 3 ADOP HUSB ou 3 ADOP WIFE selon que l'adoptant est un homme ou une femme
// Il est à noter que si 2 époux adoptent l'enfant alors 2 familles sont synthétisées
// alors que le format GED permettrait la valeur BOTH.
// Les liens sont donc individuels (1 enfant <-> 1 parent) mais passent par des familles
// virtuelles synthétisées dans ce seul but.
//
// Avec le crate ged_io il faut :
// - parcourir les évènements de l'enfant
// - garder ceux de type adoption
// - récupérer leurs liens familiaux
// - garder ceux de type enfant
// - récupérer le champ adopted_by (Husband, Wife ou Both)
// - la famille (virtuelle) ainsi référencée a 1 ou 2 époux adoptants

// Structures de données à précalculer avant de lister les individus ou les familles.
#[derive(Default)]
pub(crate) struct Adoption {
    // Map mettant en correspondance le xref de l'enfant avec les xrefs des adoptants
    // pour permettre l'indication du ou des adoptants sur l'individu adopté.
    adopted: BTreeMap<String, Vec<String>>,
    // Mashmap inverse pour permettre l'indication des enfants adoptés. Dans le HTML
    // cela sera indiqué dans la famille quand les 2 époux sont adoptants.
    adopter: BTreeMap<String, Vec<String>>,
    // Set des familles virtuelles pour ne pas les afficher dans la liste des familles.
    virtual_families: BTreeSet<String>,
}

pub(crate) static ADOPTIONS: LazyLock<std::sync::RwLock<Adoption>> =
    LazyLock::new(|| Adoption::default().into());

impl Adoption {
    // Précalcul des 3 structures de données
    // (scinder en 2 fonctions pour pouvoir utiliser le partial borrow)
    pub(crate) fn init(data: &GedcomData) {
        match ADOPTIONS.write() {
            Err(err) => {
                write_errors!(errors, {
                    errors.insert(
                        "Adoption write locking".to_string(),
                        anyhow!(err.to_string()),
                    );
                });
            }
            Ok(mut adoptions) => {
                adoptions.internal_init(data);
            }
        }
    }

    fn internal_init(&mut self, data: &GedcomData) {
        // Remplissage de adopted et de virtual_families
        for individual in &data.individuals {
            if let Some(ref individual_xref) = individual.xref {
                // Recherche familles vituelles (2 FAMC de l'évènement ADOP)
                for link in individual
                    .events
                    .iter()
                    .filter(|e| e.event == Event::Adoption)
                    .filter_map(|e| e.family_link.as_ref())
                {
                    if link.family_link_type == FamilyLinkType::Child {
                        if let Some(ref by_which_parent) = link.adopted_by {
                            let family_xref = &link.xref;
                            if let Some(family) = data.find_family(family_xref) {
                                let mut parents_adoptifs = vec![];
                                if *by_which_parent == AdoptedByWhichParent::Both
                                    || *by_which_parent == AdoptedByWhichParent::Husband
                                {
                                    if let Some(ref xref) = family.individual1 {
                                        parents_adoptifs.push(xref.clone());
                                    }
                                }
                                if *by_which_parent == AdoptedByWhichParent::Both
                                    || *by_which_parent == AdoptedByWhichParent::Wife
                                {
                                    if let Some(ref xref) = family.individual2 {
                                        parents_adoptifs.push(xref.clone());
                                    }
                                }
                                self.virtual_families.insert(family_xref.clone());
                                self.adopted
                                    .entry(individual_xref.to_string())
                                    .and_modify(|e| e.append(&mut parents_adoptifs))
                                    .or_insert(parents_adoptifs);
                            } else {
                                write_errors!(errors, {
                                    errors.insert(
                                        family_xref.clone(),
                                        anyhow!(
                                            "Famille adoptante non trouvée (xref={})",
                                            family_xref.clone()
                                        ),
                                    );
                                });
                            }
                        }
                    }
                }
            }
        }
        // Remplissage de adopter (avec partial borrow)
        let adopter = &mut self.adopter;
        let adopted = &self.adopted;
        for entry in adopted {
            for value in entry.1 {
                adopter
                    .entry(value.clone())
                    .and_modify(|e| e.push(entry.0.clone()))
                    .or_insert(vec![entry.0.clone()]);
            }
        }
    }

    // Test si c'est une famille virtuelle (pour la filtrer de la liste des familles)
    pub(crate) fn is_family_virtual(xref: &str) -> bool {
        return match ADOPTIONS.read() {
            Err(err) => {
                write_errors!(errors, {
                    errors.insert(
                        "Adoption read locking".to_string(),
                        anyhow!(err.to_string()),
                    );
                });
                false
            }
            Ok(adoptions) => adoptions.virtual_families.contains(xref),
        };
    }

    // Retourne les parents adoptifs d'un enfant adopté
    pub(crate) fn adopted(xref: &str) -> Vec<String> {
        return match ADOPTIONS.read() {
            Err(err) => {
                write_errors!(errors, {
                    errors.insert(
                        "Adoption read locking".to_string(),
                        anyhow!(err.to_string()),
                    );
                });
                vec![]
            }
            // More idiomatic than: .map(|v| v.clone()).unwrap_or(vec![])
            Ok(adoptions) => adoptions.adopted.get(xref).cloned().unwrap_or_default(),
        };
    }

    // Retourne les enfants adoptés par un parent
    pub(crate) fn adopter(xref: &str) -> Vec<String> {
        return match ADOPTIONS.read() {
            Err(err) => {
                write_errors!(errors, {
                    errors.insert(
                        "Adoption read locking".to_string(),
                        anyhow!(err.to_string()),
                    );
                });
                vec![]
            }
            Ok(adoptions) => adoptions.adopter.get(xref).cloned().unwrap_or_default(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ged_io::Gedcom;

    #[test]
    fn test_adopt() {
        let sample = r#"0 HEAD
1 GEDC
2 VERS 7.0.0
0 @I257@ INDI
1 NAME Guy /Martinet/
1 SEX M
1 FAMC @F107@
1 FAMS @F141@
1 ADOP
2 FAMC @F142@
3 ADOP HUSB
1 ADOP
2 FAMC @F143@
3 ADOP WIFE
0 @F143@ FAM
1 WIFE @I189@
0 @F142@ FAM
1 HUSB @I188@
0 TRLR"#;

        let mut doc = Gedcom::new(sample.chars()).unwrap();
        let data = doc.parse_data().unwrap();
        Adoption::init(&data);
        assert!(Adoption::is_family_virtual("@F142@"));
        assert!(Adoption::is_family_virtual("@F143@"));
        assert!(!Adoption::is_family_virtual("@F107@"));
        assert_eq!(Adoption::adopted("@I257@"), vec!["@I188@", "@I189@"]);
        assert_eq!(Adoption::adopter("@I188@"), vec!["@I257@"]);
        assert_eq!(Adoption::adopter("@I189@"), vec!["@I257@"]);
    }
}
