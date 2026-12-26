//! The shared credit roles and their names (musicindex ADR 0162 R-LANG-10).
//!
//! The "Music" group comes from MSP 2.0. The other groups and roles come from
//! `taxonomy.json` of the Podcast Taxonomy Project (podcast-namespace repository,
//! commit `f593c5da3f6ef680cd80b92d96078795744dac0b`, license CC0 1.0).
//! The list copies only the names of the groups and roles.
//!
//! The role search ignores capitals and spaces at each end.
//! It treats two or more spaces between words as one space.
//! The group search also treats hyphens and periods as word limits.
//! MSP 2.0 writes group names with hyphens and no period.

use crate::{Language, Message};

/// A role in a credit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Role {
    /// The English name of the role.
    pub name: &'static str,
    message: Message,
}

impl Role {
    const fn new(name: &'static str, message: Message) -> Self {
        Self { name, message }
    }

    /// Gives the name of the role in the selected language.
    #[must_use]
    pub fn shown_name(&self, language: Language) -> String {
        language.text(self.message, &[])
    }
}

/// A group of credit roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoleGroup {
    /// The English name of the group.
    pub name: &'static str,
    /// The roles in the sequence of the list.
    pub roles: &'static [Role],
    message: Message,
}

impl RoleGroup {
    /// Gives the name of the group in the selected language.
    #[must_use]
    pub fn shown_name(&self, language: Language) -> String {
        language.text(self.message, &[])
    }

    fn find_role(&self, role: &str) -> Option<&'static Role> {
        self.roles.iter().find(|entry| same(entry.name, role))
    }
}

const GROUPS: &[RoleGroup] = &[
    RoleGroup {
        name: "Music",
        message: Message::CreditGroupMusic,
        roles: &[
            Role::new("Band", Message::CreditRoleBand),
            Role::new("Vocalist", Message::CreditRoleVocalist),
            Role::new("Guitarist", Message::CreditRoleGuitarist),
            Role::new("Bassist", Message::CreditRoleBassist),
            Role::new("Drummer", Message::CreditRoleDrummer),
            Role::new("Keyboardist", Message::CreditRoleKeyboardist),
            Role::new("Musician", Message::CreditRoleMusician),
        ],
    },
    RoleGroup {
        name: "Creative Direction",
        message: Message::CreditGroupCreativeDirection,
        roles: &[
            Role::new("Director", Message::CreditRoleDirector),
            Role::new("Assistant Director", Message::CreditRoleAssistantDirector),
            Role::new("Executive Producer", Message::CreditRoleExecutiveProducer),
            Role::new("Senior Producer", Message::CreditRoleSeniorProducer),
            Role::new("Producer", Message::CreditRoleProducer),
            Role::new("Associate Producer", Message::CreditRoleAssociateProducer),
            Role::new(
                "Development Producer",
                Message::CreditRoleDevelopmentProducer,
            ),
            Role::new("Creative Director", Message::CreditRoleCreativeDirector),
        ],
    },
    RoleGroup {
        name: "Cast",
        message: Message::CreditGroupCast,
        roles: &[
            Role::new("Host", Message::CreditRoleHost),
            Role::new("Co-Host", Message::CreditRoleCoHost),
            Role::new("Guest Host", Message::CreditRoleGuestHost),
            Role::new("Guest", Message::CreditRoleGuest),
            Role::new("Voice Actor", Message::CreditRoleVoiceActor),
            Role::new("Narrator", Message::CreditRoleNarrator),
            Role::new("Announcer", Message::CreditRoleAnnouncer),
            Role::new("Reporter", Message::CreditRoleReporter),
        ],
    },
    RoleGroup {
        name: "Writing",
        message: Message::CreditGroupWriting,
        roles: &[
            Role::new("Author", Message::CreditRoleAuthor),
            Role::new("Editorial Director", Message::CreditRoleEditorialDirector),
            Role::new("Co-Writer", Message::CreditRoleCoWriter),
            Role::new("Writer", Message::CreditRoleWriter),
            Role::new("Songwriter", Message::CreditRoleSongwriter),
            Role::new("Guest Writer", Message::CreditRoleGuestWriter),
            Role::new("Story Editor", Message::CreditRoleStoryEditor),
            Role::new("Managing Editor", Message::CreditRoleManagingEditor),
            Role::new("Script Editor", Message::CreditRoleScriptEditor),
            Role::new("Script Coordinator", Message::CreditRoleScriptCoordinator),
            Role::new("Researcher", Message::CreditRoleResearcher),
            Role::new("Editor", Message::CreditRoleEditorWriting),
            Role::new("Fact Checker", Message::CreditRoleFactChecker),
            Role::new("Translator", Message::CreditRoleTranslator),
            Role::new("Transcriber", Message::CreditRoleTranscriber),
            Role::new("Logger", Message::CreditRoleLogger),
        ],
    },
    RoleGroup {
        name: "Audio Production",
        message: Message::CreditGroupAudioProduction,
        roles: &[
            Role::new("Studio Coordinator", Message::CreditRoleStudioCoordinator),
            Role::new("Technical Director", Message::CreditRoleTechnicalDirector),
            Role::new("Technical Manager", Message::CreditRoleTechnicalManager),
            Role::new("Audio Engineer", Message::CreditRoleAudioEngineer),
            Role::new(
                "Remote Recording Engineer",
                Message::CreditRoleRemoteRecordingEngineer,
            ),
            Role::new(
                "Post Production Engineer",
                Message::CreditRolePostProductionEngineer,
            ),
        ],
    },
    RoleGroup {
        name: "Audio Post-Production",
        message: Message::CreditGroupAudioPostProduction,
        roles: &[
            Role::new("Audio Editor", Message::CreditRoleAudioEditor),
            Role::new("Sound Designer", Message::CreditRoleSoundDesigner),
            Role::new("Foley Artist", Message::CreditRoleFoleyArtist),
            Role::new("Composer", Message::CreditRoleComposer),
            Role::new("Theme Music", Message::CreditRoleThemeMusic),
            Role::new("Music Production", Message::CreditRoleMusicProduction),
            Role::new("Music Contributor", Message::CreditRoleMusicContributor),
        ],
    },
    RoleGroup {
        name: "Administration",
        message: Message::CreditGroupAdministration,
        roles: &[
            Role::new(
                "Production Coordinator",
                Message::CreditRoleProductionCoordinator,
            ),
            Role::new("Booking Coordinator", Message::CreditRoleBookingCoordinator),
            Role::new(
                "Production Assistant",
                Message::CreditRoleProductionAssistant,
            ),
            Role::new("Content Manager", Message::CreditRoleContentManager),
            Role::new("Marketing Manager", Message::CreditRoleMarketingManager),
            Role::new(
                "Sales Representative",
                Message::CreditRoleSalesRepresentative,
            ),
            Role::new("Sales Manager", Message::CreditRoleSalesManager),
        ],
    },
    RoleGroup {
        name: "Visuals",
        message: Message::CreditGroupVisuals,
        roles: &[
            Role::new("Graphic Designer", Message::CreditRoleGraphicDesigner),
            Role::new("Cover Art Designer", Message::CreditRoleCoverArtDesigner),
        ],
    },
    RoleGroup {
        name: "Community",
        message: Message::CreditGroupCommunity,
        roles: &[Role::new(
            "Social Media Manager",
            Message::CreditRoleSocialMediaManager,
        )],
    },
    RoleGroup {
        name: "Misc.",
        message: Message::CreditGroupMisc,
        roles: &[
            Role::new("Consultant", Message::CreditRoleConsultant),
            Role::new("Intern", Message::CreditRoleIntern),
        ],
    },
    RoleGroup {
        name: "Video Production",
        message: Message::CreditGroupVideoProduction,
        roles: &[
            Role::new("Camera Operator", Message::CreditRoleCameraOperator),
            Role::new("Lighting Designer", Message::CreditRoleLightingDesigner),
            Role::new("Camera Grip", Message::CreditRoleCameraGrip),
            Role::new("Assistant Camera", Message::CreditRoleAssistantCamera),
        ],
    },
    RoleGroup {
        name: "Video Post-Production",
        message: Message::CreditGroupVideoPostProduction,
        roles: &[
            Role::new("Editor", Message::CreditRoleEditorVideo),
            Role::new("Assistant Editor", Message::CreditRoleAssistantEditor),
        ],
    },
];

/// Gives the groups in sequence, with "Music" first.
#[must_use]
pub fn groups() -> &'static [RoleGroup] {
    GROUPS
}

fn same(name: &str, input: &str) -> bool {
    let mut words = input.split_whitespace();
    name.split_whitespace().all(|word| {
        words
            .next()
            .is_some_and(|part| word.eq_ignore_ascii_case(part))
    }) && words.next().is_none()
}

/// Finds the group of the list that a feed group names.
///
/// The search ignores capitals. A space, a hyphen and a period are the limit
/// of a word. An unknown group gives `None`.
///
/// # Examples
///
/// ```
/// use musicindex_language::credit_roles::find_group;
///
/// let group = find_group("video-post-production");
/// assert_eq!(group.map(|group| group.name), Some("Video Post-Production"));
/// assert!(find_group("other-group").is_none());
/// ```
#[must_use]
pub fn find_group(group: &str) -> Option<&'static RoleGroup> {
    fn words(text: &str) -> impl Iterator<Item = &str> {
        text.split(|c: char| c.is_whitespace() || c == '-' || c == '.')
            .filter(|word| !word.is_empty())
    }

    groups().iter().find(|entry| {
        let mut input = words(group);
        words(entry.name).all(|word| {
            input
                .next()
                .is_some_and(|part| word.eq_ignore_ascii_case(part))
        }) && input.next().is_none()
    })
}

/// Gives the groups that contain the role, in the sequence of the list.
#[must_use]
pub fn groups_of(role: &str) -> Vec<&'static RoleGroup> {
    groups()
        .iter()
        .filter(|group| group.find_role(role).is_some())
        .collect()
}

/// Gives the name of the role in the selected language.
///
/// If the feed group contains the role, it selects the name.
/// If this search fails, the first group with the role supplies the name.
/// An unknown role keeps its feed text.
///
/// # Examples
///
/// ```
/// use musicindex_language::{Language, credit_roles::role_name};
///
/// assert_eq!(
///     role_name("editor", Some("video post-production"), Language::Fr),
///     "Montage"
/// );
/// ```
#[must_use]
pub fn role_name(role: &str, group: Option<&str>, language: Language) -> String {
    group
        .and_then(find_group)
        .and_then(|entry| entry.find_role(role))
        .or_else(|| groups().iter().find_map(|entry| entry.find_role(role)))
        .map_or_else(|| role.to_owned(), |entry| entry.shown_name(language))
}

/// Gives the name of the group in the selected language.
///
/// An unknown group keeps its feed text.
#[must_use]
pub fn group_name(group: &str, language: Language) -> String {
    find_group(group).map_or_else(|| group.to_owned(), |entry| entry.shown_name(language))
}
