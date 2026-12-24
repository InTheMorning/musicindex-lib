use fluent_syntax::{ast, parser};
use musicindex_language::Message;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const EN: &str = include_str!("../texts/en.ftl");

type Catalog<'a> = BTreeMap<&'a str, ast::Message<&'a str>>;

fn catalog<'a>(tag: &str, source: &'a str) -> Result<Catalog<'a>, String> {
    let resource = parser::parse(source).map_err(|(_, errors)| {
        format!("language/texts/{tag}.ftl has invalid Fluent text. {errors:?}")
    })?;
    let mut messages = BTreeMap::new();
    for entry in resource.body {
        if let ast::Entry::Message(mut message) = entry {
            let key = message.id.name;
            if message.value.is_none() {
                return Err(missing(tag, key));
            }
            message.comment = None;
            if messages.insert(key, message).is_some() {
                return Err(format!("language/texts/{tag}.ftl repeats `{key}`."));
            }
        }
    }
    Ok(messages)
}

fn missing(tag: &str, key: &str) -> String {
    format!(
        "ADR 0162 R-LANG-8: `{tag}` has no text for `{key}`. Add the key to language/texts/{tag}.ftl."
    )
}

fn message_variables<'a>(message: &ast::Message<&'a str>) -> BTreeSet<&'a str> {
    let mut variables = BTreeSet::new();
    if let Some(value) = &message.value {
        pattern_variables(value, &mut variables);
    }
    for attribute in &message.attributes {
        pattern_variables(&attribute.value, &mut variables);
    }
    variables
}

fn pattern_variables<'a>(pattern: &ast::Pattern<&'a str>, variables: &mut BTreeSet<&'a str>) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            expression_variables(expression, variables);
        }
    }
}

fn expression_variables<'a>(expr: &ast::Expression<&'a str>, variables: &mut BTreeSet<&'a str>) {
    match expr {
        ast::Expression::Inline(expr) => inline_variables(expr, variables),
        ast::Expression::Select { selector, variants } => {
            inline_variables(selector, variables);
            for variant in variants {
                pattern_variables(&variant.value, variables);
            }
        }
    }
}

fn inline_variables<'a>(expr: &ast::InlineExpression<&'a str>, variables: &mut BTreeSet<&'a str>) {
    match expr {
        ast::InlineExpression::VariableReference { id } => {
            variables.insert(id.name);
        }
        ast::InlineExpression::FunctionReference { arguments, .. }
        | ast::InlineExpression::TermReference {
            arguments: Some(arguments),
            ..
        } => {
            for expression in &arguments.positional {
                inline_variables(expression, variables);
            }
            for argument in &arguments.named {
                inline_variables(&argument.value, variables);
            }
        }
        ast::InlineExpression::Placeable { expression } => {
            expression_variables(expression, variables);
        }
        ast::InlineExpression::StringLiteral { .. }
        | ast::InlineExpression::NumberLiteral { .. }
        | ast::InlineExpression::MessageReference { .. }
        | ast::InlineExpression::TermReference {
            arguments: None, ..
        } => {}
    }
}

fn check_translation(
    tag: &str,
    source: &str,
    english: &Catalog<'_>,
    base: Option<(&str, &Catalog<'_>)>,
) -> Result<(), String> {
    let translated = catalog(tag, source)?;
    if translated.is_empty() {
        return Ok(());
    }
    if base.is_none()
        && let Some(key) = english.keys().find(|key| !translated.contains_key(*key))
    {
        return Err(missing(tag, key));
    }
    for (key, message) in &translated {
        if let Some((base_tag, base)) = base {
            let Some(base_message) = base.get(key) else {
                return Err(format!(
                    "ADR 0162 R-LANG-8: `{tag}` has `{key}`, but `{base_tag}` has no text for it. Add the key to language/texts/{base_tag}.ftl."
                ));
            };
            if message == base_message {
                return Err(format!(
                    "ADR 0162 R-LANG-8: `{tag}` and `{base_tag}` have the same text for `{key}`. Remove the key from language/texts/{tag}.ftl."
                ));
            }
        }
        let Some(english_message) = english.get(key) else {
            return Err(format!(
                "ADR 0162 R-LANG-8: `{tag}` has an unknown key `{key}`. See language/texts/en.ftl."
            ));
        };
        let names = message_variables(english_message);
        if let Some(name) = message_variables(message).difference(&names).next() {
            return Err(format!(
                "ADR 0162 R-LANG-8: `{tag}` uses an unknown value `{name}` for `{key}`. See language/texts/en.ftl."
            ));
        }
    }
    Ok(())
}

#[test]
fn english_matches_the_message_enum() {
    let english = catalog("en", EN).unwrap();
    let keys: BTreeSet<_> = Message::ALL.iter().map(|message| message.key()).collect();
    assert_eq!(keys.len(), Message::ALL.len());
    assert_eq!(english.keys().copied().collect::<BTreeSet<_>>(), keys);
}

#[test]
fn translations_match_english() {
    let english = catalog("en", EN).unwrap();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("texts");
    for entry in fs::read_dir(&folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|extension| extension.to_str()) == Some("ftl") {
            let tag = path.file_stem().unwrap().to_str().unwrap();
            if tag != "en" {
                let source = fs::read_to_string(&path).unwrap();
                if let Some((base_tag, _)) = tag.split_once('-') {
                    let base_source =
                        fs::read_to_string(folder.join(format!("{base_tag}.ftl"))).unwrap();
                    let base = catalog(base_tag, &base_source).unwrap();
                    check_translation(tag, &source, &english, Some((base_tag, &base))).unwrap();
                } else {
                    check_translation(tag, &source, &english, None).unwrap();
                }
            }
        }
    }
}

#[test]
fn translation_guard_reports_an_absent_key() {
    let english = catalog("en", "count-sat = { NUMBER($count) } sats\nother = Other").unwrap();
    assert_eq!(
        check_translation("fr", "other = Autre", &english, None),
        Err("ADR 0162 R-LANG-8: `fr` has no text for `count-sat`. Add the key to language/texts/fr.ftl.".into())
    );
}

#[test]
fn translation_guard_reports_an_unknown_value_inside_a_select() {
    let english = catalog("en", "count-sat = { NUMBER($count) } sats").unwrap();
    let source = "count-sat = { PLURAL($count) ->\n   *[other] { NUMBER($other) } sats\n    }";
    assert!(
        check_translation("fr", source, &english, None)
            .unwrap_err()
            .contains("`other` for `count-sat`")
    );
}

#[test]
fn variant_guard_accepts_a_file_with_only_changed_text() {
    let english = catalog("en", "count-sat = { NUMBER($count) } sats\nother = Other").unwrap();
    let french = catalog("fr", "count-sat = { NUMBER($count) } sats\nother = Autre").unwrap();
    let source = "count-sat = { NUMBER($count) } satoshis";
    assert_eq!(
        check_translation("fr-CA", source, &english, Some(("fr", &french))),
        Ok(())
    );
}

#[test]
fn variant_guard_reports_a_key_absent_from_the_base() {
    let english = catalog("en", "count-sat = { NUMBER($count) } sats").unwrap();
    let french = catalog("fr", "").unwrap();
    let source = "count-sat = { NUMBER($count) } satoshis";
    assert_eq!(
        check_translation("fr-CA", source, &english, Some(("fr", &french))),
        Err("ADR 0162 R-LANG-8: `fr-CA` has `count-sat`, but `fr` has no text for it. Add the key to language/texts/fr.ftl.".into())
    );
}

#[test]
fn variant_guard_reports_text_that_matches_the_base() {
    let english = catalog("en", "count-sat = { NUMBER($count) } sats").unwrap();
    let french = catalog("fr", "count-sat = { NUMBER($count) } satoshis").unwrap();
    let source = "# Quebec French\ncount-sat = { NUMBER( $count ) } satoshis";
    assert_eq!(
        check_translation("fr-CA", source, &english, Some(("fr", &french))),
        Err("ADR 0162 R-LANG-8: `fr-CA` and `fr` have the same text for `count-sat`. Remove the key from language/texts/fr-CA.ftl.".into())
    );
}

#[test]
fn variant_guard_reports_an_unknown_value() {
    let english = catalog("en", "count-sat = { NUMBER($count) } sats").unwrap();
    let french = catalog("fr", "count-sat = { NUMBER($count) } satoshis").unwrap();
    let source = "count-sat = { NUMBER($total) } satoshis";
    assert_eq!(
        check_translation("fr-CA", source, &english, Some(("fr", &french))),
        Err("ADR 0162 R-LANG-8: `fr-CA` uses an unknown value `total` for `count-sat`. See language/texts/en.ftl.".into())
    );
}
