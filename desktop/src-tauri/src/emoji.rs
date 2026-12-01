//! LINE emoji: the bundled free pack and any pack the account bought, shared
//! with the pickers. IDs/artwork are listed at
//! https://developers.line.biz/en/docs/messaging-api/emoji-list/ and LINE's CDN.
use std::collections::HashMap;

use line_rs::client::{Decoration, Emoji, MessageInput};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Catalog {
    product_id: String,
    count: u16,
    /// The pack's own name for each emoji, e.g. `001` → "heart eyes Moon".
    alt_texts: HashMap<String, String>,
}

/// A product or emoji id as LINE writes it: no separators that could escape
/// the id's place in a CDN path or a `PAID:` reaction key.
pub fn safe_id(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// One emoji the picker can send or react with.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EmojiRef {
    pub product_id: String,
    pub emoji_id: String,
    pub version: i64,
    pub animated: bool,
    pub name: String,
}

/// A message with one emoji. Its text is the emoji's name in parentheses,
/// e.g. "(heart eyes Moon)", which LINE shows wherever it can't draw the
/// picture: notifications, copied text, search.
pub fn input(e: &EmojiRef) -> Result<MessageInput, String> {
    if !safe_id(&e.product_id) || !safe_id(&e.emoji_id) {
        return Err("invalid_emoji".into());
    }
    let catalog: Catalog = serde_json::from_str(include_str!("../../src/lib/basicEmoji.json"))
        .expect("bundled emoji catalog");
    if e.product_id == catalog.product_id {
        let id = e.emoji_id.as_str();
        let number = id.parse::<u16>().map_err(|_| "invalid_emoji")?;
        if number == 0 || number > catalog.count || format!("{number:03}") != id {
            return Err("invalid_emoji".into());
        }
        let name = catalog
            .alt_texts
            .get(id)
            .filter(|n| !n.is_empty())
            .map_or("unknown", String::as_str);
        return Ok(MessageInput::decorated(&[Decoration::emoji(
            Emoji::new(catalog.product_id, id),
            &format!("({name})"),
        )]));
    }
    // A bought pack: the server enforces ownership, we just name and version it.
    let name = e.name.trim();
    let name = if name.is_empty() { "unknown" } else { name };
    let emoji = Emoji {
        version: Some(e.version.max(1)),
        resource_type: Some(if e.animated { "ANIMATION" } else { "STATIC" }.into()),
        ..Emoji::new(e.product_id.clone(), &e.emoji_id)
    };
    Ok(MessageInput::decorated(&[Decoration::emoji(emoji, &format!("({name})"))]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn free(id: &str) -> EmojiRef {
        EmojiRef {
            product_id: "670e0cce840a8236ddd4ee4c".into(),
            emoji_id: id.into(),
            version: 1,
            animated: false,
            name: String::new(),
        }
    }

    #[test]
    fn native_emoji_covers_the_whole_text_and_declares_ownership() {
        for id in ["001", "211"] {
            let input = input(&free(id)).unwrap();
            let text = input.text.unwrap();
            let replace: serde_json::Value =
                serde_json::from_str(&input.content_metadata["REPLACE"]).unwrap();
            let resource = &replace["sticon"]["resources"][0];
            assert_eq!(resource["S"], 0);
            assert_eq!(resource["E"], text.encode_utf16().count());
            assert_eq!(resource["sticonId"], id);
            assert_eq!(resource["resourceType"], "STATIC");
            let owners: Vec<String> =
                serde_json::from_str(&input.content_metadata["STICON_OWNERSHIP"]).unwrap();
            assert_eq!(resource["productId"], owners[0]);
            assert_eq!(owners[0], "670e0cce840a8236ddd4ee4c");
            assert!(input.e2ee.is_none()); // Keep the normal E2EE negotiation.
        }
    }

    #[test]
    fn text_is_the_emoji_name() {
        assert_eq!(input(&free("001")).unwrap().text.as_deref(), Some("(heart eyes Moon)"));
        assert_eq!(input(&free("211")).unwrap().text.as_deref(), Some("(nine)"));
    }

    #[test]
    fn every_emoji_has_a_name() {
        let catalog: Catalog =
            serde_json::from_str(include_str!("../../src/lib/basicEmoji.json")).unwrap();
        for n in 1..=catalog.count {
            assert!(catalog.alt_texts.contains_key(&format!("{n:03}")), "{n:03}");
        }
    }

    #[test]
    fn bought_emoji_keeps_its_pack_version_and_animation() {
        let input = input(&EmojiRef {
            product_id: "5ac21e6c040ab15980c9b444".into(),
            emoji_id: "002".into(),
            version: 3,
            animated: true,
            name: "thumbs up".into(),
        })
        .unwrap();
        assert_eq!(input.text.as_deref(), Some("(thumbs up)"));
        let replace: serde_json::Value =
            serde_json::from_str(&input.content_metadata["REPLACE"]).unwrap();
        let resource = &replace["sticon"]["resources"][0];
        assert_eq!(resource["productId"], "5ac21e6c040ab15980c9b444");
        assert_eq!(resource["sticonId"], "002");
        assert_eq!(resource["version"], 3);
        assert_eq!(resource["resourceType"], "ANIMATION");
        let owners: Vec<String> =
            serde_json::from_str(&input.content_metadata["STICON_OWNERSHIP"]).unwrap();
        assert_eq!(owners, ["5ac21e6c040ab15980c9b444"]);
    }

    #[test]
    fn rejects_unknown_or_noncanonical_emoji() {
        for id in ["", "000", "212", "1", "0001", "../001", "abc"] {
            assert!(input(&free(id)).is_err(), "{id}");
        }
        for bad in [
            EmojiRef { product_id: "../x".into(), ..free("001") },
            EmojiRef { emoji_id: String::new(), ..free("001") },
        ] {
            assert!(input(&bad).is_err(), "{:?}", bad);
        }
    }
}
