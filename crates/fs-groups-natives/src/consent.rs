//! The consent of a nesting link (user decision Q39, 28.12.2026).
//!
//! Pattern: Specification over data - the consent is a SETTING by group kind, never a fixed owner rule: the setting `nesting.consent` of a
//! group kind names the decision type that answers for that group ("the group" = a vote of the members, "the owner", "the moderator", ...).
//! A group made by the admin carries no request; one established group decides for itself; two established groups: both sides decide.
//! The decision itself is an operator of the decisions module: this file only says WHICH sides must answer.

/// One side of a nesting link: an established group (with the decision type its kind names) or a group the admin just made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConsentSide {
    /// Made by the admin for this link: no request.
    MadeByAdmin,
    /// An established group; the decision type its kind names in the setting `nesting.consent`.
    Established(String),
}

/// The decision types that must all answer `Decided` before the link is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestingConsent {
    /// One entry per side that has to decide, in the order (child, parent); empty = no request.
    pub required: Vec<String>,
}

/// The consent rule.
pub struct Consent;

impl Consent {
    /// Which decision types must answer for a link between `child` and `parent`.
    #[must_use]
    pub fn required(child: &ConsentSide, parent: &ConsentSide) -> NestingConsent {
        let mut required = Vec::new();
        for side in [child, parent] {
            if let ConsentSide::Established(kind) = side {
                required.push(kind.clone());
            }
        }
        NestingConsent { required }
    }
}
