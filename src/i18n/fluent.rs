use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

use super::Language;

const EN_FTL: &str = include_str!("locales/en.ftl");

const LOCALE_SOURCES: [(Language, &str); 12] = [
    (Language::En, EN_FTL),
    (Language::Es, include_str!("locales/es.ftl")),
    (Language::ZhHans, include_str!("locales/zh-Hans.ftl")),
    (Language::Fr, include_str!("locales/fr.ftl")),
    (Language::De, include_str!("locales/de.ftl")),
    (Language::Ja, include_str!("locales/ja.ftl")),
    (Language::Ru, include_str!("locales/ru.ftl")),
    (Language::PtBr, include_str!("locales/pt-BR.ftl")),
    (Language::It, include_str!("locales/it.ftl")),
    (Language::Ko, include_str!("locales/ko.ftl")),
    (Language::Id, include_str!("locales/id.ftl")),
    (Language::Tr, include_str!("locales/tr.ftl")),
];

type Bundle = FluentBundle<FluentResource>;

#[derive(Debug, Clone, Copy)]
pub enum Arg<'a> {
    Str(&'a str),
    Num(i64),
}

fn bundle(language: Language) -> &'static Bundle {
    static BUNDLES: OnceLock<Vec<Bundle>> = OnceLock::new();
    let bundles = BUNDLES.get_or_init(|| {
        LOCALE_SOURCES
            .iter()
            .map(|(lang, source)| build_bundle(*lang, source))
            .collect()
    });
    let index = LOCALE_SOURCES
        .iter()
        .position(|(lang, _)| *lang == language)
        .unwrap_or(language.index());
    &bundles[index]
}

fn build_bundle(language: Language, source: &str) -> Bundle {
    let resource = match FluentResource::try_new(source.to_owned()) {
        Ok(resource) => resource,
        Err((_, errors)) => {
            panic!(
                "invalid Fluent resource for {}: {errors:?}",
                language.as_str()
            )
        }
    };
    let mut bundle = Bundle::new_concurrent(vec![locale_id(language)]);
    bundle.set_use_isolating(false);
    if let Err(errors) = bundle.add_resource(resource) {
        panic!(
            "invalid Fluent bundle for {}: {errors:?}",
            language.as_str()
        );
    }
    bundle
}

fn locale_id(language: Language) -> LanguageIdentifier {
    let tag = match language {
        Language::En => "en",
        Language::PtBr => "pt-BR",
        Language::Es => "es",
        Language::Fr => "fr",
        Language::De => "de",
        Language::It => "it",
        Language::Ru => "ru",
        Language::Ja => "ja",
        Language::Ko => "ko",
        Language::ZhHans => "zh-Hans",
        Language::Id => "id",
        Language::Tr => "tr",
    };
    tag.parse().expect("valid locale identifier")
}

fn format_in(language: Language, id: &str, args: Option<&FluentArgs>) -> Option<String> {
    let bundle = bundle(language);
    let pattern = bundle.get_message(id)?.value()?;
    let mut errors = Vec::new();
    Some(
        bundle
            .format_pattern(pattern, args, &mut errors)
            .into_owned(),
    )
}

pub fn text(language: Language, id: &'static str) -> &'static str {
    static CACHE: OnceLock<Mutex<HashMap<(Language, &'static str), &'static str>>> =
        OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(value) = cache
        .lock()
        .expect("fluent cache lock")
        .get(&(language, id))
        .copied()
    {
        return value;
    }
    let resolved = format_in(language, id, None)
        .or_else(|| {
            (language != Language::En)
                .then(|| format_in(Language::En, id, None))
                .flatten()
        })
        .unwrap_or_else(|| id.to_owned());
    let leaked: &'static str = Box::leak(resolved.into_boxed_str());
    cache
        .lock()
        .expect("fluent cache lock")
        .insert((language, id), leaked);
    leaked
}

pub fn format(language: Language, id: &'static str, args: &[(&str, Arg<'_>)]) -> String {
    let fluent_args = build_args(args);
    format_in(language, id, Some(&fluent_args))
        .or_else(|| {
            (language != Language::En)
                .then(|| format_in(Language::En, id, Some(&fluent_args)))
                .flatten()
        })
        .unwrap_or_else(|| id.to_owned())
}

fn build_args(args: &[(&str, Arg<'_>)]) -> FluentArgs<'static> {
    let mut fluent_args = FluentArgs::new();
    for (name, value) in args {
        let value = match value {
            Arg::Str(text) => FluentValue::from(text.to_string()),
            Arg::Num(number) => FluentValue::from(*number),
        };
        fluent_args.set(name.to_string(), value);
    }
    fluent_args
}

pub fn english_message_ids() -> Vec<&'static str> {
    EN_FTL
        .lines()
        .filter_map(|line| {
            if line.starts_with(char::is_whitespace) || line.starts_with('#') {
                return None;
            }
            let (id, _) = line.split_once(" = ")?;
            (!id.is_empty()).then_some(id)
        })
        .collect()
}

#[cfg(test)]
pub fn has_message(language: Language, id: &str) -> bool {
    bundle(language).get_message(id).is_some()
}

#[cfg(test)]
pub fn resource_error_count(language: Language) -> usize {
    let source = LOCALE_SOURCES
        .iter()
        .find(|(lang, _)| *lang == language)
        .map(|(_, source)| *source)
        .unwrap_or(EN_FTL);
    match FluentResource::try_new(source.to_owned()) {
        Ok(_) => 0,
        Err((_, errors)) => errors.len(),
    }
}
