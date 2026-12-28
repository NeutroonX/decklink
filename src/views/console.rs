use serde::Serialize;

use super::{deck::stack_names, link::Link};
use crate::{
    deck::{Art, art},
    models::links,
};

/// For `console.html`. Svelte draws the screen from `data`.
#[derive(Debug, Serialize)]
pub struct ConsolePage {
    pub screen: &'static str,
    pub data: String,
}

#[derive(Serialize)]
struct Arrange {
    links: Vec<Link>,
    art: &'static Art,
}

#[derive(Serialize)]
struct Editor {
    link: Option<Link>,
    stack: Vec<&'static str>,
    art: &'static Art,
}

impl ConsolePage {
    pub fn arrange(deck: Vec<links::Model>) -> serde_json::Result<Self> {
        let data = Arrange {
            links: deck.into_iter().map(Link::from).collect(),
            art: art(),
        };
        Ok(Self {
            screen: "arrange",
            data: script_json(&data)?,
        })
    }

    /// The form for a new link, or for changing one. A card that is being edited is not in the
    /// stack as well.
    pub fn editor(
        edited: Option<links::Model>,
        visible: &[links::Model],
    ) -> serde_json::Result<Self> {
        let id = edited.as_ref().map(|link| link.id);
        let data = Editor {
            stack: stack_names(visible.iter().filter(|link| Some(link.id) != id)),
            link: edited.map(Link::from),
            art: art(),
        };
        Ok(Self {
            screen: "editor",
            data: script_json(&data)?,
        })
    }
}

/// JSON that is safe inside a `<script>` element, whatever a link is called.
///
/// All of these characters can only occur inside a string, where an escape means the same.
fn script_json(data: &impl Serialize) -> serde_json::Result<String> {
    Ok(serde_json::to_string(data)?
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029"))
}

#[cfg(test)]
mod tests {
    use super::script_json;

    #[test]
    fn no_text_can_end_the_script_element() {
        let hostile = "</script><img onerror=alert(1)> <!-- & \u{2028} \u{2029} \" \\";
        let json = script_json(&hostile).unwrap();
        assert!(
            !json.contains(['<', '>', '&', '\u{2028}', '\u{2029}']),
            "{json}"
        );
        assert_eq!(serde_json::from_str::<String>(&json).unwrap(), hostile);
    }
}
