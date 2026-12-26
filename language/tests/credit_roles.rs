use musicindex_language::{
    Language,
    credit_roles::{find_group, group_name, groups, groups_of, role_name},
};

const OWNER: &str = "musicindex ADR 0162 R-LANG-10";
const CASES: &str = include_str!("../cases/credit-roles-cases.json");

// The fixture uses literal UTF-8 strings and a fixed field sequence.
struct Fixture<'a>(&'a str);

impl<'a> Fixture<'a> {
    fn take(&mut self, token: &str) -> bool {
        if let Some(rest) = self.0.trim_start().strip_prefix(token) {
            self.0 = rest;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, token: &str) {
        assert!(
            self.take(token),
            "{OWNER}. Correct the case file. Expected {token:?} before {:?}.",
            self.0.lines().next()
        );
    }

    fn string(&mut self) -> &'a str {
        self.expect("\"");
        let (value, rest) = self.0.split_once('"').expect("Add the closing quote.");
        assert!(
            !value.contains(['\\', '\n', '\r', '\t']),
            "{OWNER}. Use literal UTF-8 text in the case file."
        );
        self.0 = rest;
        value
    }

    fn field(&mut self, name: &str) {
        assert_eq!(self.string(), name, "{OWNER}. Correct the case field.");
        self.expect(":");
    }

    fn check_cases(&mut self, key: &str, has_role: bool) {
        self.field(key);
        self.expect("[");
        assert!(!self.take("]"), "{OWNER}. Add a case to {key}.");
        loop {
            self.expect("{");
            self.field("owner");
            let owner = self.string();
            self.expect(",");
            let role = has_role.then(|| {
                self.field("role");
                let role = self.string();
                self.expect(",");
                role
            });
            self.field("group");
            let group = if has_role && self.take("null") {
                None
            } else {
                Some(self.string())
            };
            self.expect(",");
            self.field("names");
            self.expect("{");
            for (index, language) in [Language::En, Language::Fr, Language::FrCa]
                .into_iter()
                .enumerate()
            {
                if index > 0 {
                    self.expect(",");
                }
                self.field(language.tag());
                let expected = self.string();
                let actual = match role {
                    Some(role) => role_name(role, group, language),
                    None => group_name(group.expect("Add a group name."), language),
                };
                assert_eq!(
                    actual,
                    expected,
                    "{owner}. Correct the {} name for role {role:?} and group {group:?}.",
                    language.tag()
                );
            }
            self.expect("}");
            self.expect("}");
            if self.take("]") {
                break;
            }
            self.expect(",");
        }
    }
}

#[test]
fn shared_credit_role_cases() {
    let mut fixture = Fixture(CASES);
    fixture.expect("{");
    fixture.check_cases("role_cases", true);
    fixture.expect(",");
    fixture.check_cases("group_cases", false);
    fixture.expect("}");
    assert!(
        fixture.0.trim().is_empty(),
        "{OWNER}. Remove the text after the last closing brace."
    );
}

#[test]
fn the_list_has_music_and_all_taxonomy_groups_and_roles() {
    let all = groups();
    assert_eq!(all.len(), 12, "{OWNER}. Restore the 12 groups.");
    assert_eq!(all[0].name, "Music", "{OWNER}. Put the Music group first.");
    assert_eq!(
        all[0].roles.len(),
        7,
        "{OWNER}. Restore the seven roles of the Music group."
    );
    assert_eq!(
        all[1..]
            .iter()
            .map(|group| group.roles.len())
            .sum::<usize>(),
        63,
        "{OWNER}. Restore the 63 roles of the Podcast Taxonomy."
    );
}

#[test]
fn the_english_messages_match_the_list_names() {
    for group in groups() {
        assert_eq!(
            group.shown_name(Language::En),
            group.name,
            "{OWNER}. Use the name of {} in the English message.",
            group.name
        );
        for role in group.roles {
            assert_eq!(
                role.shown_name(Language::En),
                role.name,
                "{OWNER}. Use the name of {} in the English message.",
                role.name
            );
        }
    }
}

#[test]
fn only_editor_is_in_two_groups() {
    for group in groups() {
        for role in group.roles.iter().filter(|role| role.name != "Editor") {
            assert_eq!(
                groups_of(role.name),
                [group],
                "{OWNER}. Keep {} in its taxonomy group only.",
                role.name
            );
        }
    }
    let editor_groups: Vec<_> = groups_of("  eDiToR ")
        .into_iter()
        .map(|group| group.name)
        .collect();
    assert_eq!(
        editor_groups,
        ["Writing", "Video Post-Production"],
        "{OWNER}. Put Editor in Writing and Video Post-Production, in that sequence."
    );
    assert_eq!(
        groups_of("  ASSISTANT   director  ")
            .first()
            .map(|group| group.name),
        Some("Creative Direction"),
        "{OWNER}. Ignore capitals. Match two or more spaces between words as one space."
    );
    assert!(
        groups_of("Guitar").is_empty(),
        "{OWNER}. Return no groups for an unknown role."
    );
}

#[test]
fn find_group_finds_each_group_in_each_feed_form() {
    for group in groups() {
        let lower = group.name.to_lowercase();
        let hyphens = lower.replace(' ', "-").replace('.', "");
        let spaces = lower.replace('-', " ");
        for form in [group.name, &lower, &hyphens, &spaces] {
            assert_eq!(
                find_group(form),
                Some(group),
                "{OWNER}. Read a space, a hyphen and a period as the limit of a word in {form:?}."
            );
        }
    }
    for unknown in ["", "-", "post-production", "video-post-production-team"] {
        assert_eq!(
            find_group(unknown),
            None,
            "{OWNER}. Return no group for {unknown:?}."
        );
    }
}
