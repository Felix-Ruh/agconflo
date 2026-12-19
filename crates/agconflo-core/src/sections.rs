//! A workflow document's sections: named groups of its instances, nested, as a person draws them,
//! read apart from the definition a run follows and run by nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// One section a workflow document declares under `sections.<name>`.
// @A section of a workflow document read apart from its definition,TRACE_SECTIONS_SECTION,trace,[],[DEC_SECTIONS_READ_APART]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// Its name, which an instance's `section` and another section's `within` name.
    pub name: String,
    /// What it is called, as a person reads it, when it says.
    pub title: Option<String>,
    /// The section holding it, or `None` for one at the top.
    pub within: Option<String>,
    /// The text labelling it with what it was built from, when it has one.
    pub label: Option<String>,
}

/// A workflow document's sections, in the order written, and the section each instance names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sections {
    /// The sections declared.
    pub sections: Vec<Section>,
    /// Each instance naming a section, and that section, in the order the instances are written.
    pub placed: Vec<(String, String)>,
}

impl Sections {
    /// The section `instance` lies in, if it names one.
    pub fn of(&self, instance: &str) -> Option<&str> {
        self.placed
            .iter()
            .find(|(placed, _)| placed == instance)
            .map(|(_, section)| section.as_str())
    }
}

/// What is wrong with a document's sections.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SectionDefect {
    /// An instance names a section the document does not declare.
    InstanceInNoSuchSection {
        /// The instance.
        instance: String,
        /// The section it names.
        section: String,
    },
    /// A section lies within one the document does not declare.
    WithinNoSuchSection {
        /// The section.
        section: String,
        /// The section it names as holding it.
        within: String,
    },
    /// Sections each lying within the next, the last within the first.
    Circle {
        /// The sections, from the first of them in the order written.
        sections: Vec<String>,
    },
    /// A section holding no instance and no section.
    Empty {
        /// The section.
        section: String,
    },
}

impl fmt::Display for SectionDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InstanceInNoSuchSection { instance, section } => write!(
                f,
                "the instance '{instance}' lies in the section '{section}', which the document does not declare"
            ),
            Self::WithinNoSuchSection { section, within } => write!(
                f,
                "the section '{section}' lies within '{within}', which the document does not declare"
            ),
            Self::Circle { sections } => write!(
                f,
                "the sections {} lie each within the next, the last within the first",
                sections
                    .iter()
                    .map(|section| format!("'{section}'"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Empty { section } => write!(
                f,
                "the section '{section}' holds no instance and no section"
            ),
        }
    }
}

// @Every fault of a document's sections named,IMPL_SECTIONS_DEFECTS,impl,[CREQ_SECTIONS_DEFECTS_NAMED],[DEC_SECTIONS_READ_APART]
/// Every defect of `sections`: each reference to a section not declared, each circle of sections
/// once, and each section holding nothing; none where they are sound.
pub fn section_defects(sections: &Sections) -> Vec<SectionDefect> {
    let declared: BTreeMap<&str, &Section> = sections
        .sections
        .iter()
        .map(|section| (section.name.as_str(), section))
        .collect();
    let mut defects = Vec::new();
    for (instance, section) in &sections.placed {
        if !declared.contains_key(section.as_str()) {
            defects.push(SectionDefect::InstanceInNoSuchSection {
                instance: instance.clone(),
                section: section.clone(),
            });
        }
    }
    for section in &sections.sections {
        if let Some(within) = &section.within {
            if !declared.contains_key(within.as_str()) {
                defects.push(SectionDefect::WithinNoSuchSection {
                    section: section.name.clone(),
                    within: within.clone(),
                });
            }
        }
    }
    let mut circled: BTreeSet<String> = BTreeSet::new();
    for section in &sections.sections {
        let mut path: Vec<&str> = Vec::new();
        let mut at = Some(section.name.as_str());
        while let Some(name) = at {
            if let Some(start) = path.iter().position(|&seen| seen == name) {
                let circle: Vec<&str> = path[start..].to_vec();
                if circle.iter().all(|name| !circled.contains(*name)) {
                    let first = sections
                        .sections
                        .iter()
                        .position(|section| circle.contains(&section.name.as_str()))
                        .unwrap_or(0);
                    let from = circle
                        .iter()
                        .position(|&name| name == sections.sections[first].name)
                        .unwrap_or(0);
                    let ordered: Vec<String> = circle[from..]
                        .iter()
                        .chain(&circle[..from])
                        .map(|&name| name.to_owned())
                        .collect();
                    circled.extend(ordered.iter().cloned());
                    defects.push(SectionDefect::Circle { sections: ordered });
                }
                break;
            }
            path.push(name);
            at = declared
                .get(name)
                .and_then(|section| section.within.as_deref());
        }
    }
    for section in &sections.sections {
        let holds_instance = sections
            .placed
            .iter()
            .any(|(_, placed)| *placed == section.name);
        let holds_section = sections
            .sections
            .iter()
            .any(|inner| inner.within.as_deref() == Some(section.name.as_str()));
        if !holds_instance && !holds_section {
            defects.push(SectionDefect::Empty {
                section: section.name.clone(),
            });
        }
    }
    defects
}

#[cfg(test)]
fn section(name: &str, within: Option<&str>) -> Section {
    Section {
        name: name.to_owned(),
        title: None,
        within: within.map(str::to_owned),
        label: None,
    }
}

#[cfg(test)]
fn sections(declared: &[(&str, Option<&str>)], placed: &[(&str, &str)]) -> Sections {
    Sections {
        sections: declared
            .iter()
            .map(|&(name, within)| section(name, within))
            .collect(),
        placed: placed
            .iter()
            .map(|&(instance, section)| (instance.to_owned(), section.to_owned()))
            .collect(),
    }
}

#[test]
fn sound_sections_have_no_defect() {
    let nested = sections(
        &[
            ("plan", None),
            ("each", Some("plan")),
            ("inner", Some("each")),
        ],
        &[("decide", "plan"), ("try", "inner")],
    );
    assert_eq!(section_defects(&nested), Vec::new());
    assert_eq!(nested.of("try"), Some("inner"));
    assert_eq!(nested.of("elsewhere"), None);
    assert_eq!(section_defects(&Sections::default()), Vec::new());
}

#[test]
fn section_defects_named() {
    let faulty = sections(
        &[
            ("a", Some("b")),
            ("b", Some("c")),
            ("c", Some("a")),
            ("lost", Some("gone")),
            ("empty", None),
        ],
        &[("x", "a"), ("y", "nowhere"), ("z", "lost")],
    );
    assert_eq!(
        section_defects(&faulty),
        [
            SectionDefect::InstanceInNoSuchSection {
                instance: "y".to_owned(),
                section: "nowhere".to_owned()
            },
            SectionDefect::WithinNoSuchSection {
                section: "lost".to_owned(),
                within: "gone".to_owned()
            },
            SectionDefect::Circle {
                sections: vec!["a".to_owned(), "b".to_owned(), "c".to_owned()]
            },
            SectionDefect::Empty {
                section: "empty".to_owned()
            },
        ]
    );
    assert_eq!(
        SectionDefect::Circle {
            sections: vec!["a".to_owned(), "b".to_owned()]
        }
        .to_string(),
        "the sections 'a', 'b' lie each within the next, the last within the first"
    );
    // A section within itself is a circle of one.
    let own = sections(&[("self", Some("self"))], &[("x", "self")]);
    assert_eq!(
        section_defects(&own),
        [SectionDefect::Circle {
            sections: vec!["self".to_owned()]
        }]
    );
}
