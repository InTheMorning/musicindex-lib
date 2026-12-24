use fluent_syntax::{ast, parser};
use musicindex_language::Message;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const EN: &str = include_str!("../texts/en.ftl");

type Catalog<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

fn catalog<'a>(tag: &str, source: &'a str) -> Result<Catalog<'a>, String> {
    let resource = parser::parse(source).map_err(|(_, errors)| {
        format!("language/texts/{tag}.ftl has invalid Fluent text. {errors:?}")
    })?;
    let mut messages = BTreeMap::new();
    for entry in resource.body {
        if let ast::Entry::Message(message) = entry {
            let key = message.id.name;
            let value = message.value.ok_or_else(|| missing(tag, key))?;
            let mut variables = BTreeSet::new();
            pattern_variables(&value, &mut variables);
            for attribute in &message.attributes {
                pattern_variables(&attribute.value, &mut variables);
            }
            if messages.insert(key, variables).is_some() {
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

fn check_translation(tag: &str, source: &str, english: &Catalog<'_>) -> Result<(), String> {
    let translated = catalog(tag, source)?;
    if translated.is_empty() {
        return Ok(());
    }
    for key in english.keys() {
        if !translated.contains_key(key) {
            return Err(missing(tag, key));
        }
    }
    for (key, names_in_translation) in &translated {
        let Some(names) = english.get(key) else {
            return Err(format!(
                "ADR 0162 R-LANG-8: `{tag}` has an unknown key `{key}`. See language/texts/en.ftl."
            ));
        };
        if let Some(name) = names_in_translation.difference(names).next() {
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
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|extension| extension.to_str()) == Some("ftl") {
            let tag = path.file_stem().unwrap().to_str().unwrap();
            if tag != "en" {
                let source = fs::read_to_string(&path).unwrap();
                check_translation(tag, &source, &english).unwrap();
            }
        }
    }
}

#[test]
fn translation_guard_reports_an_absent_key() {
    let english = catalog("en", "count-sat = { NUMBER($count) } sats\nother = Other").unwrap();
    assert_eq!(
        check_translation("fr", "other = Autre", &english),
        Err("ADR 0162 R-LANG-8: `fr` has no text for `count-sat`. Add the key to language/texts/fr.ftl.".into())
    );
}

#[test]
fn translation_guard_reports_an_unknown_value_inside_a_select() {
    let english = catalog("en", "count-sat = { NUMBER($count) } sats").unwrap();
    let source = "count-sat = { PLURAL($count) ->\n   *[other] { NUMBER($other) } sats\n    }";
    assert!(
        check_translation("fr", source, &english)
            .unwrap_err()
            .contains("`other` for `count-sat`")
    );
}
