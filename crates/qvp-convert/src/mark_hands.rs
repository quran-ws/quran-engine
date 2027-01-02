//! The hands of a print's side marks: which of their ornaments the printed page mirrors, as a
//! census of the print lists them mark by mark.
//!
//! The list is JSON: `mushaf`, the print's id, and `marks`, each with its `page`,
//! `order_from_top`, `hand` of the ornament above the box and, on a mark with a second one below,
//! `lower_hand`. A hand is `plain`, as the ornament set draws it, or `mirrored`.
//!
//! `sajdah_apart: true` says the print sets a sajdah that shares a line with a division in a box
//! of its own below it. On the pages where it does, the list has one mark more for each, with the
//! hand `plain`; where the print draws the two as one, the list has one.
use crate::json::Json;
use crate::Converted;
use qvp_format::{MarkHands, HAND_LOWER, HAND_UPPER};
use std::collections::BTreeMap;

/// The list of one print.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hands {
    pub print: String,
    /// The print sets a sajdah beside a division as a mark of its own.
    pub sajdah_apart: bool,
    /// For each page, the byte of each of its marks from the top.
    pages: BTreeMap<u16, Vec<u8>>,
}

impl Hands {
    /// How many marks the list has for a page.
    fn listed(&self, page: u16) -> usize {
        self.pages.get(&page).map_or(0, Vec::len)
    }

    /// The bytes of a page that has `has` side marks. A list with another count for the page is
    /// an error: one that is a mark short would turn the wrong ones.
    pub fn of_page(&self, page: u16, has: usize) -> Result<Vec<u8>, String> {
        let marks = self.pages.get(&page).cloned().unwrap_or_default();
        match has == marks.len() {
            true => Ok(marks),
            false => Err(format!("page {page} has {has} side marks, the list {}", marks.len())),
        }
    }
}

pub fn parse(json: &[u8]) -> Result<Hands, String> {
    let v = Json::parse(json)?;
    let print = v.s("mushaf").to_owned();
    if print.is_empty() {
        return Err("no mushaf".into());
    }
    let mut marks = BTreeMap::new();
    for m in v.get("marks").ok_or("no marks")?.arr() {
        let whole = |name: &str| {
            let n = m.f(name).filter(|n| n.fract() == 0.0 && (0.0..=f64::from(u16::MAX)).contains(n));
            n.map(|n| n as u16).ok_or_else(|| format!("a mark without a whole {name}"))
        };
        let (page, order) = (whole("page")?, whole("order_from_top")?);
        let hand = |name: &str, bit: u8| match m.get(name).map(|h| h.str()) {
            None => Ok(0),
            Some(Some("plain")) => Ok(0),
            Some(Some("mirrored")) => Ok(bit),
            Some(_) => Err(format!("page {page}: {name} is neither plain nor mirrored")),
        };
        if m.get("hand").is_none() {
            return Err(format!("page {page}: a mark without a hand"));
        }
        let byte = hand("hand", HAND_UPPER)? | hand("lower_hand", HAND_LOWER)?;
        if marks.insert((page, order), byte).is_some() {
            return Err(format!("page {page}: mark {order} is listed twice"));
        }
    }
    let mut pages: BTreeMap<u16, Vec<u8>> = BTreeMap::new();
    for ((page, order), byte) in marks {
        let of_page = pages.entry(page).or_default();
        if usize::from(order) != of_page.len() {
            return Err(format!("page {page}: no mark {} before mark {order}", of_page.len()));
        }
        of_page.push(byte);
    }
    let sajdah_apart = v.get("sajdah_apart").is_some_and(|b| b == &Json::Bool(true));
    Ok(Hands { print, sajdah_apart, pages })
}

/// Give a converted page the hands of its marks, after [`crate::attach_index`]. The list must be
/// of the page's own mushaf, `edition`, and have as many marks for the page as it has.
pub fn attach(c: &mut Converted, edition: &str, hands: &Hands) -> Result<(), String> {
    if edition != hands.print {
        return Err(format!("the list is of {}, the page of {edition:?}", hands.print));
    }
    let page = qvp_core::Page::from_data(c.page.clone()).map_err(|e| format!("{e:?}"))?;
    let (together, shared) = (page.n_ornamented_marks(), page.n_shared_sajdahs());
    let apart = hands.sajdah_apart && hands.listed(c.page.header.page) == together + shared;
    let has = if apart { together + shared } else { together };
    let marks = hands.of_page(c.page.header.page, has)?;
    c.page.mark_hands = MarkHands { print: hands.print.clone(), marks };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The print of 1405 AH sets the sajdah of pages 309, 334 and 379 in a box of its own under
    /// the quarter's mark: its list has both.
    #[test]
    fn the_list_of_1405_has_the_sajdah_boxes_as_marks() {
        let hands = parse(include_bytes!("mark_hands/hafs-kfgqpc-1405.json")).unwrap();
        assert!(hands.sajdah_apart);
        for page in [309, 334, 379] {
            let marks = hands.of_page(page, 2).unwrap();
            assert_eq!(marks[1], 0, "{page}: a box has no ornament to turn");
        }
        assert!(!parse(br#"{"mushaf":"m","marks":[]}"#).unwrap().sajdah_apart);
    }

    #[test]
    fn a_list_says_each_mark_s_hands_and_nothing_else() {
        let list = br#"{"mushaf":"hafs-kfgqpc-1405","marks":[
            {"page":11,"order_from_top":0,"hand":"mirrored","lower_hand":"mirrored"},
            {"page":454,"order_from_top":1,"hand":"mirrored"},
            {"page":454,"order_from_top":0,"hand":"plain"},
            {"page":272,"order_from_top":0,"hand":"mirrored","lower_hand":"plain"}]}"#;
        let hands = parse(list).unwrap();
        assert_eq!(hands.print, "hafs-kfgqpc-1405");
        let of = |p: u16| hands.pages[&p].clone();
        assert_eq!(of(11), [HAND_UPPER | HAND_LOWER]);
        assert_eq!(of(272), [HAND_UPPER]);
        assert_eq!(of(454), [0, HAND_UPPER]);
        assert_eq!(hands.of_page(454, 2).unwrap(), [0, HAND_UPPER]);
        assert_eq!(hands.of_page(3, 0).unwrap(), Vec::<u8>::new());
        for (page, has) in [(454, 1), (454, 3), (3, 1), (11, 0)] {
            assert!(hands.of_page(page, has).unwrap_err().contains("side marks"), "{page} {has}");
        }
        for (marks, why) in [
            (r#"{"page":1,"order_from_top":0,"hand":"left"}"#, "neither"),
            (r#"{"page":1,"order_from_top":0}"#, "without a hand"),
            (r#"{"page":1,"order_from_top":1,"hand":"plain"}"#, "no mark 0"),
            (r#"{"page":1,"hand":"plain"}"#, "order_from_top"),
        ] {
            let error = parse(format!(r#"{{"mushaf":"m","marks":[{marks}]}}"#).as_bytes()).unwrap_err();
            assert!(error.contains(why), "{error}");
        }
    }
}
