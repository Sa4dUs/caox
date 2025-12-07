use fluent_bundle::{FluentBundle, FluentResource};
use std::collections::HashMap;
use std::fs;
use std::str::pattern;
use unic_langid::LanguageIdentifier;

pub struct I18n {
    bundles: HashMap<String, FluentBundle<FluentResource>>,
}

impl I18n {
    pub fn new(path: &str) -> Self {
        let mut bundles = HashMap::new();

        for entry in fs::read_dir(path).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("ftl") {
                let lang = path.file_stem().unwrap().to_str().unwrap().to_string();

                let source = fs::read_to_string(&path).unwrap();
                let resource = FluentResource::try_new(source).unwrap();

                let langid: LanguageIdentifier = lang.parse().unwrap();
                let mut bundle = FluentBundle::new(vec![langid]);

                bundle.add_resource(resource).unwrap();
                bundles.insert(lang.clone(), bundle);
            }
        }

        Self { bundles }
    }

    pub fn t(&self, lang: &str, key: &str) -> String {
        if let Some(bundle) = self.bundles.get(lang) {
            if let Some(msg) = bundle.get_message(key) {
                if let Some(pattern) = msg.value() {
                    let mut errors = vec![];
                    return bundle
                        .format_pattern(pattern, None, &mut errors)
                        .to_string();
                }
            }
        }
        key.to_string()
    }
}
