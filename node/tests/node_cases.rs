use musicindex_node::{
    AddressError, DEFAULT_NODE, ListResponse, Overrides, Service, ServiceList, ServiceListError,
    Services, ServicesError, check_base, is_private_address, node_services, parse_service_list,
    service_list_url,
};
use serde_json::Value;

fn text<'a>(case: &'a Value, key: &str) -> &'a str {
    case[key].as_str().unwrap()
}

fn optional_base(case: &Value, key: &str) -> Option<String> {
    case[key].as_str().map(str::to_owned)
}

fn address_error(code: &str) -> AddressError {
    match code {
        "scheme" => AddressError::Scheme,
        "form" => AddressError::Form,
        "not_private" => AddressError::NotPrivate,
        _ => panic!("Unknown address error {code}."),
    }
}

fn service(case: &Value) -> Service {
    match text(case, "service") {
        "index" => Service::Index,
        "image_cache" => Service::ImageCache,
        "lyrics" => Service::Lyrics,
        "relay" => Service::Relay,
        "push" => Service::Push,
        code => panic!("Unknown service {code}."),
    }
}

fn list_error(case: &Value, code: &str) -> ServiceListError {
    match code {
        "json" => ServiceListError::Json,
        "version" => ServiceListError::Version,
        "missing_index" => ServiceListError::MissingIndex,
        "base" => ServiceListError::Base {
            service: service(case),
            error: address_error(text(case, "address_error")),
        },
        _ => panic!("Unknown list error {code}."),
    }
}

fn services_error(case: &Value, code: &str) -> ServicesError {
    match code {
        "node" => ServicesError::Node(address_error(text(case, "address_error"))),
        "override" => ServicesError::Override {
            service: service(case),
            error: address_error(text(case, "address_error")),
        },
        "list" => ServicesError::List(list_error(case, text(case, "list_error"))),
        "request" => ServicesError::Request,
        _ => panic!("Unknown services error {code}."),
    }
}

#[test]
fn node_cases() {
    let file: Value = serde_json::from_str(include_str!("../cases/node-cases.json")).unwrap();
    let addresses = file["address_cases"].as_array().unwrap();
    let lists = file["list_cases"].as_array().unwrap();
    let services = file["services_cases"].as_array().unwrap();
    for case in addresses {
        let input = text(case, "text");
        let expected = case["error"].as_str().map_or_else(
            || Ok(text(case, "base").to_owned()),
            |code| Err(address_error(code)),
        );
        assert_eq!(check_base(input), expected, "{case}");
        assert_eq!(
            service_list_url(input),
            expected.map(|base| format!("{base}/.well-known/musicindex.json")),
            "{case}"
        );
    }
    for case in lists {
        let expected = if let Some(code) = case["error"].as_str() {
            Err(list_error(case, code))
        } else {
            let list = &case["list"];
            Ok(ServiceList {
                index: text(list, "index").to_owned(),
                image_cache: optional_base(list, "image_cache"),
                lyrics: optional_base(list, "lyrics"),
                relay: optional_base(list, "relay"),
                push: optional_base(list, "push"),
            })
        };
        assert_eq!(
            parse_service_list(text(case, "body").as_bytes()),
            expected,
            "{case}"
        );
    }
    for case in services {
        let response = match case["response"].as_str() {
            Some("not_found") => ListResponse::NotFound,
            Some("failed") => ListResponse::Failed,
            None => ListResponse::Body(text(&case["response"], "body").as_bytes().to_vec()),
            Some(code) => panic!("Unknown list response {code}."),
        };
        let overrides = &case["overrides"];
        let overrides = Overrides {
            index: optional_base(overrides, "index"),
            image_cache: optional_base(overrides, "image_cache"),
            lyrics: optional_base(overrides, "lyrics"),
            relay: optional_base(overrides, "relay"),
        };
        let expected = if let Some(code) = case["error"].as_str() {
            Err(services_error(case, code))
        } else {
            let services = &case["services"];
            Ok(Services {
                index: text(services, "index").to_owned(),
                image_cache: optional_base(services, "image_cache"),
                lyrics: optional_base(services, "lyrics"),
                relay: text(services, "relay").to_owned(),
                push: optional_base(services, "push"),
            })
        };
        assert_eq!(
            node_services(text(case, "node"), &response, &overrides),
            expected,
            "{case}"
        );
    }
    let count = addresses.len() + lists.len() + services.len();
    println!("Node: {count} cases passed");
}

#[test]
fn utility_functions() {
    assert_eq!(DEFAULT_NODE, "https://musicindex.org");
    assert!(is_private_address("fd12::5".parse().unwrap()));
    assert!(!is_private_address("::ffff:192.168.1.20".parse().unwrap()));
    assert_eq!(parse_service_list(&[0xff]), Err(ServiceListError::Json));
}
