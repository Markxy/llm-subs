//! Model slugs carry a version, as in `gpt-6.1-luna`. That is enough to tell when the
//! model list holds a newer version of the same model.

use super::{ChatGptModel, DEFAULT_MODEL};

/// What stays the same from one version of a model to the next: `gpt` and `luna`.
#[derive(PartialEq, Eq)]
struct Series<'a> {
    family: &'a str,
    tier: &'a str,
}

/// The model a ChatGPT provider starts with: the newest listed version of [`DEFAULT_MODEL`].
pub fn default_model(models: &[ChatGptModel]) -> Option<&ChatGptModel> {
    latest_in_series(DEFAULT_MODEL, models)
}

/// The newest listed version of the model `slug` names, when it is newer than `slug`.
pub fn newer_version<'a>(slug: &str, models: &'a [ChatGptModel]) -> Option<&'a ChatGptModel> {
    let (_, current) = parse(slug)?;
    latest_in_series(slug, models).filter(|latest| parse(&latest.slug).is_some_and(|(_, version)| version > current))
}

fn latest_in_series<'a>(slug: &str, models: &'a [ChatGptModel]) -> Option<&'a ChatGptModel> {
    let (series, _) = parse(slug)?;
    models
        .iter()
        .filter_map(|model| {
            let (model_series, version) = parse(&model.slug)?;
            (model_series == series).then_some((version, model))
        })
        .max_by(|(a, _), (b, _)| a.cmp(b))
        .map(|(_, model)| model)
}

/// `gpt-6.1-luna` -> the series `gpt`/`luna` and the version `[6, 1]`.
fn parse(slug: &str) -> Option<(Series<'_>, Vec<u32>)> {
    let mut start = 0;
    for part in slug.split('-') {
        let end = start + part.len();
        if let Some(version) = parse_version(part) {
            let series = Series { family: slug[..start].trim_end_matches('-'), tier: slug[end..].trim_start_matches('-') };
            return Some((series, version));
        }
        start = end + 1;
    }
    None
}

fn parse_version(part: &str) -> Option<Vec<u32>> {
    let mut version: Vec<u32> = part.split('.').map(|number| number.parse().ok()).collect::<Option<_>>()?;
    // 6 and 6.0 are the same version.
    while version.len() > 1 && version.last() == Some(&0) {
        version.pop();
    }
    Some(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn models(slugs: &[&str]) -> Vec<ChatGptModel> {
        slugs
            .iter()
            .map(|slug| ChatGptModel {
                slug: slug.to_string(),
                display_name: slug.to_string(),
                reasoning_levels: Vec::new(),
                default_reasoning_level: None,
                context_window: None,
            })
            .collect()
    }

    fn newer(slug: &str, listed: &[&str]) -> Option<String> {
        newer_version(slug, &models(listed)).map(|model| model.slug.clone())
    }

    #[test]
    fn finds_the_newest_version_of_the_same_model() {
        let listed = ["gpt-6-luna", "gpt-6.1-sol", "gpt-6.1-luna", "gpt-6.10-luna", "gpt-6.2-luna"];
        assert_eq!(newer("gpt-6-luna", &listed).as_deref(), Some("gpt-6.10-luna"));
        assert_eq!(newer("gpt-5.6-luna", &listed).as_deref(), Some("gpt-6.10-luna"));
        assert_eq!(newer("gpt-6-sol", &listed).as_deref(), Some("gpt-6.1-sol"));
    }

    #[test]
    fn stays_with_the_newest_and_with_other_models() {
        let listed = ["gpt-6-luna", "gpt-6.0-luna", "gpt-7-sol", "gpt-7"];
        assert_eq!(newer("gpt-6-luna", &listed), None);
        assert_eq!(newer("gpt-6-terra", &listed), None);
        assert_eq!(newer("some-model", &listed), None);
    }

    #[test]
    fn the_default_is_the_newest_of_its_series() {
        let listed = models(&["gpt-7-sol", "gpt-6-luna", "gpt-6.1-luna"]);
        assert_eq!(default_model(&listed).map(|model| model.slug.as_str()), Some("gpt-6.1-luna"));
        assert!(default_model(&models(&["gpt-7-sol"])).is_none());
    }
}
