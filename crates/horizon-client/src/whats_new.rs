//! Horizon PE: what a release brought, said once on the title screen of the first start with it
//! (game/pocket/whats_new.rs), whether the app was updated or installed new.
//!
//! Only what a player notices or asked for: the features, and the faults reported in this
//! port's issues. Each line is one short sentence, so the card is read in a moment.
//!
//! A release that follows others closely carries their notes under its own ([`Earlier`], the
//! newest first): the card scrolls, and whoever skipped a release reads what it brought too.

/// A release's notes.
#[derive(Debug, PartialEq, Eq)]
pub struct Notes {
    pub version: &'static str,
    /// How the touch controls are played now, said first: what a player must know to enjoy
    /// them. None where a release changed nothing about them.
    pub controls: &'static [&'static str],
    pub new: &'static [&'static str],
    pub fixed: &'static [&'static str],
    /// The releases before, when they are so recent that many never saw their notes: shown
    /// under these, the newest first, below what the card shows at first.
    pub earlier: &'static [Earlier],
    /// Horizon PE: the card has a "New mods" button, which lists the mods this release added
    /// to the Catalog ([`new_mods`]).
    pub mods_list: bool,
}

/// An earlier release's notes as a later one's card carries them: its lines word for word,
/// without the ones said above them on the same card.
#[derive(Debug, PartialEq, Eq)]
pub struct Earlier {
    /// The part's title on the card.
    pub heading: &'static str,
    /// The version whose notes these are.
    pub version: &'static str,
    /// Its own Controls part, all of it.
    pub controls: &'static [&'static str],
    pub new: &'static [&'static str],
    pub fixed: &'static [&'static str],
}

const CONTROLS_1_1_1: &[&str] = &[
    "Hold Attack to keep hitting. No tapping: it hits each time your weapon is ready.",
    "Hold Use to keep placing. Blocks go the same way, so a bridge stays straight.",
    "Hitbox size: raise it and a near miss still hits. Options > Controls > Touch.",
];
const NEW_1_1_1: &[&str] = &["Your own music keeps playing while you play."];
const FIXED_1_1_1: &[&str] = &[
    "Leaves and plants wave again with a shader pack.",
    "The mods button on the title screen follows a build to its end.",
    "The Catalog no longer offers mods an iPhone can't run.",
];

/// 1.1.1's notes under a later release's: all of them, its Controls part too.
const EARLIER_1_1_1: Earlier = Earlier {
    heading: "In 1.1.1, the release before",
    version: "1.1.1",
    controls: CONTROLS_1_1_1,
    new: NEW_1_1_1,
    fixed: FIXED_1_1_1,
};

/// 1.1.0's notes under a later release's: its own lines, but for its two about holding Attack
/// and Use, which 1.1.1's Controls part, above them on every card that carries these, says.
const EARLIER_1_1_0: Earlier = Earlier {
    heading: "In 1.1.0",
    version: "1.1.0",
    controls: &[],
    new: &[
        "The game engine is over 31,000 changes newer (Starling 0.8 to 0.9).",
        "A bigger hotbar you can slide along. Its size is in the Control Hub.",
        "A Catalog button on the title screen: mods, shaders and resource packs.",
        "Mods from the catalog are built into the app from Options > Mods.",
    ],
    fixed: &[
        "A mouse now works on iPhone and iPad.",
        "HDR can be turned on in the video settings.",
        "The catalog lists far more mods.",
        "The game no longer crashes at a grindstone.",
    ],
};

const NOTES: &[Notes] = &[
    Notes {
        version: "1.1.2",
        // The controls are played as 1.1.1's part below says: 1.1.2 adds options and the buttons
        // a zoom or waypoint mod brings, nothing a player must learn.
        controls: &[],
        // Every change a player can see (the owner's word, 2026-11-30): the card scrolls.
        new: &[
            "A build with your mods now takes about 5 minutes, not 30 to 60.",
            "36 older-format mods are in the Catalog, under Older. Tap New mods to see them.",
            "ViaHorizon in the Catalog joins servers of older versions, 1.8 up to 1.21.",
            "Zoom and waypoint mods bring their touch buttons, shown only with the mod.",
            "The Mods page names a mod that makes a build take 30 to 60 minutes.",
            "The Mods page says how many builds are ahead of yours, and can stop yours.",
            "A finished build put away by mistake can be brought back on the Mods page.",
            "The Catalog says Installed for a built-in mod, and when a mod is unfinished.",
            "Hotbar Magnifier: turn it off in the Control Hub's Buttons tab.",
            "Virtual mouse: two fingers scroll, and a tap off the chat hides the keyboard.",
        ],
        fixed: &[
            "With Frame Generation on, the game no longer freezes as a world opens.",
            "You can type in the forms a server shows you, such as a login.",
            "Hold Attack keeps hitting other players, as it does monsters.",
            "Mods keep their settings when you close the game.",
            "A mod's key works from the touch buttons, such as VeinSweep's sneak.",
            "An older mod's own screen brings up the keyboard for its text boxes.",
            "Shader packs made for Iris work fully again, such as Photon's moving plants.",
            "The Mods page follows a build as it goes, without being opened again.",
        ],
        // 1.1.1 and 1.1.0 came out days before: their news is said again, the newer first,
        // for whoever skipped them.
        earlier: &[EARLIER_1_1_1, EARLIER_1_1_0],
        mods_list: true,
    },
    Notes {
        version: "1.1.1",
        // 1.1.0 came out the day before: its controls and its news are said again here, for
        // whoever went from 1.0.0 straight to this one.
        controls: CONTROLS_1_1_1,
        new: NEW_1_1_1,
        fixed: FIXED_1_1_1,
        earlier: &[EARLIER_1_1_0],
        mods_list: false,
    },
    NOTES_1_1_0,
];

const NOTES_1_1_0: Notes = Notes {
    version: "1.1.0",
    controls: &[],
    new: &[
        "The game engine is over 31,000 changes newer (Starling 0.8 to 0.9).",
        "Hold Attack on a monster: no tapping, it hits each time your weapon is ready.",
        "Hold Use with blocks: they all go the same way, so a bridge stays straight.",
        "A bigger hotbar you can slide along. Its size is in the Control Hub.",
        "A Catalog button on the title screen: mods, shaders and resource packs.",
        "Mods from the catalog are built into the app from Options > Mods.",
    ],
    fixed: &[
        "A mouse now works on iPhone and iPad.",
        "HDR can be turned on in the video settings.",
        "The catalog lists far more mods.",
        "The game no longer crashes at a grindstone.",
    ],
    earlier: &[],
    mods_list: false,
};

/// The notes of `version`, if it has any.
pub fn notes(version: &str) -> Option<&'static Notes> {
    NOTES.iter().find(|notes| notes.version == version)
}

/// Horizon PE: the mods 1.1.2 added to the Catalog, the older-format ones a build of this
/// release takes (`mod_builds::older`), one line each for the card's list, by name: what it does
/// and how long a build with it takes. `built`: the ids of the mods in this app, which say so
/// instead.
pub fn new_mods(built: &std::collections::BTreeSet<String>) -> Vec<String> {
    use crate::mod_builds::{FULL_MINUTES, USUAL_MINUTES, older, older_catalog};
    let index: serde_json::Value = serde_json::from_str(&older_catalog()).unwrap_or_default();
    let mut rows: Vec<(String, String)> = index["projects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|project| {
            let id = project["id"].as_str()?;
            let how = older().get(id)?;
            let name = project["name"].as_str().unwrap_or(id).trim();
            let summary = project["summary"].as_str().unwrap_or_default().trim();
            let summary = summary.trim_end_matches('.').trim();
            // One that starts by naming the mod again ("Horizon Atlas: a minimap ...") names it
            // once, the name before it.
            let summary = match summary.split_once(": ") {
                Some((first, rest))
                    if !rest.is_empty() && first.to_lowercase().contains(&name.to_lowercase()) =>
                {
                    let mut chars = rest.chars();
                    chars
                        .next()
                        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
                        .unwrap_or_default()
                }
                _ => summary.to_owned(),
            };
            let time = if built.contains(id) {
                "In this app already.".to_owned()
            } else if how.full {
                format!("A build with it takes {FULL_MINUTES} minutes.")
            } else {
                format!("A build with it takes about {USUAL_MINUTES} minutes.")
            };
            // A summary that is only the name says nothing more.
            let line = if summary.is_empty() || summary.eq_ignore_ascii_case(name) {
                format!("{name}. {time}")
            } else {
                format!("{name}: {summary}. {time}")
            };
            Some((name.to_lowercase(), line))
        })
        .collect();
    rows.sort();
    rows.into_iter().map(|(_, line)| line).collect()
}

/// The notes to show an app of `version`: its own, unless they were seen. `seen`: the version
/// whose notes the player last closed, as the app wrote it down.
pub fn due(version: &str, seen: Option<&str>) -> Option<&'static Notes> {
    notes(version).filter(|notes| seen.map(str::trim) != Some(notes.version))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notes_show_once_for_an_update_and_for_a_new_install() {
        let notes = due("1.1.0", None).expect("a new install");
        assert_eq!(notes.version, "1.1.0");
        assert!(due("1.1.0", Some("1.0.0")).is_some(), "an update");
        assert!(due("1.1.0", Some("1.1.0\n")).is_none(), "seen");
        assert!(due("1.0.0", None).is_none(), "a version without notes");
        assert!(due("", None).is_none());
        // Each release has its own: an app of 1.1.0 that updates reads 1.1.1's.
        assert_eq!(
            due("1.1.1", Some("1.1.0")).map(|n| n.version),
            Some("1.1.1")
        );
        assert_eq!(
            due("1.1.2", Some("1.1.1")).map(|n| n.version),
            Some("1.1.2")
        );
    }

    /// The time a build takes is said as the Mods page says it (`mod_builds::USUAL_MINUTES`).
    #[test]
    fn the_notes_give_the_build_time_the_mods_page_gives() {
        let notes = notes("1.1.2").expect("1.1.2's notes");
        let said = format!("about {} minutes", crate::mod_builds::USUAL_MINUTES);
        assert!(notes.new.iter().any(|line| line.contains(&said)), "{said}");
    }

    /// The card's "New mods" list: every older-format mod the release builds, once, by name,
    /// each saying how long a build with it takes, or that the app has it; and the notes say
    /// how many there are.
    #[test]
    fn the_new_mods_list_names_every_mod_the_catalog_gained() {
        let older = crate::mod_builds::older();
        let none = std::collections::BTreeSet::new();
        let list = new_mods(&none);
        assert_eq!(list.len(), older.len());
        assert!(list.len() >= 30, "{}", list.len());
        // By name: the words before the line's first ':' or '.'.
        let names: Vec<String> = list
            .iter()
            .map(|line| line.split([':', '.']).next().unwrap_or_default().to_lowercase())
            .collect();
        assert!(names.windows(2).all(|w| w[0] <= w[1]), "{names:?}");
        for line in &list {
            assert!(line.ends_with(" minutes."), "{line}");
            assert!(!line.contains(".."), "{line}");
            // The name once: a summary that names the mod again starts after it.
            let name = line.split([':', '.']).next().unwrap_or_default();
            assert_eq!(
                line.matches(&format!("{name}:")).count(),
                1.min(line.matches(':').count()),
                "{line}"
            );
        }
        let atlas = list.iter().find(|l| l.starts_with("Atlas")).expect("Atlas");
        assert!(atlas.starts_with("Atlas: A minimap, world map"), "{atlas}");
        let via = list.iter().find(|l| l.starts_with("ViaHorizon")).expect("ViaHorizon");
        assert!(via.ends_with("takes 30 to 60 minutes."), "{via}");
        let zoom = list.iter().find(|l| l.starts_with("Zoom")).expect("Zoom");
        assert!(zoom.ends_with("about 5 minutes."), "{zoom}");
        // One this app has says so.
        let built: std::collections::BTreeSet<String> = ["zoom".to_owned()].into();
        let with = new_mods(&built);
        assert!(with.iter().any(|l| l.starts_with("Zoom") && l.ends_with("In this app already.")));
        // The notes' count is the list's.
        let notes = notes("1.1.2").expect("1.1.2's notes");
        assert!(notes.mods_list);
        let said = format!("{} older-format mods are in the Catalog", list.len());
        assert!(notes.new.iter().any(|line| line.starts_with(&said)), "{said}");
    }

    /// 1.1.2's card has its own notes, then 1.1.1's, then 1.1.0's.
    #[test]
    fn the_newest_card_carries_the_two_releases_before_it_in_order() {
        let notes = notes("1.1.2").expect("1.1.2's notes");
        let carried: Vec<_> = notes.earlier.iter().map(|e| e.version).collect();
        assert_eq!(carried, ["1.1.1", "1.1.0"]);
    }

    /// What a card carries of an earlier release is that release's own lines, word for word,
    /// each of them or said above it on the same card: nothing of it is lost or reworded.
    #[test]
    fn an_earlier_releases_notes_are_its_own_words() {
        let mut carried = 0;
        for notes in NOTES {
            // A Controls part above an earlier release's: the card's own, then each part's.
            let mut controls_above = !notes.controls.is_empty();
            for earlier in notes.earlier {
                carried += 1;
                assert!(earlier.heading.contains(earlier.version));
                let theirs = super::notes(earlier.version).expect("the earlier release's notes");
                // Its Controls part whole, unless the card's own is the same one.
                if notes.controls != theirs.controls {
                    assert_eq!(earlier.controls, theirs.controls);
                }
                for (ours, own) in [(earlier.new, theirs.new), (earlier.fixed, theirs.fixed)] {
                    assert!(!ours.is_empty());
                    for line in ours {
                        assert!(own.contains(line), "{line}");
                    }
                    // The lines left out are the ones a Controls part above them says.
                    let left: Vec<_> = own.iter().filter(|l| !ours.contains(*l)).collect();
                    assert!(left.iter().all(|l| l.starts_with("Hold ")), "{left:?}");
                    assert!(left.is_empty() || controls_above, "{left:?}");
                }
                controls_above |= !earlier.controls.is_empty();
            }
        }
        assert_eq!(carried, 3, "1.1.1 carries one release, 1.1.2 two");
    }

    /// Each line is one short sentence. (1.1.2's card names every change, the owner's word,
    /// and scrolls; the releases before kept theirs to a screen.)
    #[test]
    fn the_notes_are_short() {
        for notes in NOTES {
            assert!(!notes.new.is_empty() && !notes.fixed.is_empty());
            if notes.version != "1.1.2" {
                // What the card shows before it is scrolled: a heading costs a line and a half,
                // and the card is no taller with three of them.
                let headings = if notes.controls.is_empty() { 2 } else { 3 };
                let lines = notes.controls.len() + notes.new.len() + notes.fixed.len();
                assert!(lines + 2 * headings <= 14, "a card, not a page");
            }
            let earlier = notes.earlier.iter();
            let earlier = earlier.flat_map(|e| e.controls.iter().chain(e.new).chain(e.fixed));
            let own = notes.controls.iter().chain(notes.new).chain(notes.fixed);
            for line in own.chain(earlier) {
                assert!(line.chars().count() <= 80, "{line}");
                assert!(line.ends_with('.'), "{line}");
            }
        }
    }
}
