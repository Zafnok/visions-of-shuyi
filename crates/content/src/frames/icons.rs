//! The icons before a weapon's or an item's name in the picture look
//! (`assets/ui/icons.ron`, ticket 1382; `docs/design/look-and-feel.md`,
//! *Windows (the picture look)*, question 5): one picture per weapon kind
//! and per kind of item, in the bought art's `ui/` folder. Format:
//! `assets/ui/README.md`.
//!
//! Every kind must be named, so a new weapon kind or item kind fails the
//! file's check until it has an icon. A build without the pictures (a
//! public one) has no icons, and the lists show names alone.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::Deserialize;
use shuyi_assets::image::Picture;
use trpg_core::item::ItemDef;
use trpg_core::weapon::WeaponKind;

use super::picture;
use crate::error::ContentError;
use crate::image::ImageTable;
use crate::ron_loader::parse_ron;

/// The icons file inside the asset bundle.
pub const ICONS_PATH: &str = "ui/icons.ron";

/// Every weapon kind, each of which needs an icon.
pub const WEAPON_KINDS: [WeaponKind; 5] = [
    WeaponKind::Sword,
    WeaponKind::Spear,
    WeaponKind::Axe,
    WeaponKind::Bow,
    WeaponKind::Gauntlet,
];

/// What an icon stands for: a weapon's kind, or the kind of an item that
/// isn't a weapon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IconKind {
    /// A weapon of this kind.
    Weapon(WeaponKind),
    /// Armor.
    Armor,
    /// An accessory.
    Accessory,
    /// A consumable (a vulnerary, an elixir).
    Consumable,
    /// A promotion or reclass seal.
    Seal,
}

impl IconKind {
    /// The icon `item` shows.
    pub const fn of(item: &ItemDef) -> Self {
        match item {
            ItemDef::Weapon(w) => Self::Weapon(w.kind),
            ItemDef::Armour(_) => Self::Armor,
            ItemDef::Accessory(_) => Self::Accessory,
            ItemDef::Consumable(_) => Self::Consumable,
            ItemDef::Seal(_) => Self::Seal,
        }
    }
}

/// The icons whose pictures this build has.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ItemIcons {
    icons: BTreeMap<IconKind, Picture>,
}

impl ItemIcons {
    /// The icon of `kind`, if this build has its picture.
    pub fn get(&self, kind: IconKind) -> Option<Picture> {
        self.icons.get(&kind).copied()
    }

    /// Whether this build has no icon at all.
    pub fn is_empty(&self) -> bool {
        self.icons.is_empty()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IconsFile {
    weapons: BTreeMap<WeaponKind, String>,
    armor: String,
    accessory: String,
    consumable: String,
    seal: String,
}

/// Parses icons `source` (errors attributed to `file`), checking that
/// every weapon kind has an icon (the other kinds are fields the file
/// can't leave out), and keeps the icons whose pictures `images` has.
pub fn from_source(
    file: &str,
    source: &str,
    images: &ImageTable,
) -> Result<ItemIcons, Vec<ContentError>> {
    let raw: IconsFile = parse_ron(file, source).map_err(|e| vec![e])?;
    let missing: Vec<ContentError> = WEAPON_KINDS
        .iter()
        .filter(|k| !raw.weapons.contains_key(k))
        .map(|k| ContentError::new(file, format!("no icon for the weapon kind {k:?}")))
        .collect();
    if !missing.is_empty() {
        return Err(missing);
    }
    let named = raw
        .weapons
        .iter()
        .map(|(&k, p)| (IconKind::Weapon(k), p))
        .chain([
            (IconKind::Armor, &raw.armor),
            (IconKind::Accessory, &raw.accessory),
            (IconKind::Consumable, &raw.consumable),
            (IconKind::Seal, &raw.seal),
        ]);
    let icons = named
        .filter_map(|(kind, path)| Some((kind, picture(path, images)?.0)))
        .collect();
    Ok(ItemIcons { icons })
}

#[cfg(test)]
mod tests {
    use shuyi_assets::image::ImageInfo;

    use super::*;

    const GOOD: &str = r#"(
        weapons: {
            Sword: "icons/sword.png",
            Spear: "icons/spear.png",
            Axe: "icons/axe.png",
            Bow: "icons/bow.png",
            Gauntlet: "icons/gauntlet.png",
        },
        armor: "icons/armor.png",
        accessory: "icons/accessory.png",
        consumable: "icons/consumable.png",
        seal: "icons/seal.png",
    )"#;

    fn images(names: &[&'static str]) -> ImageTable {
        let icon = ImageInfo::new(16, 16);
        ImageTable::new(names.iter().map(|n| (*n, icon)).collect())
    }

    #[test]
    fn every_kind_has_its_picture() {
        let all = [
            "ui/icons/sword.png",
            "ui/icons/spear.png",
            "ui/icons/axe.png",
            "ui/icons/bow.png",
            "ui/icons/gauntlet.png",
            "ui/icons/armor.png",
            "ui/icons/accessory.png",
            "ui/icons/consumable.png",
            "ui/icons/seal.png",
        ];
        let images = images(&all);
        let icons = from_source("ui/icons.ron", GOOD, &images).unwrap();
        assert!(!icons.is_empty(), "a build with the pictures has icons");
        let kinds = WEAPON_KINDS.map(IconKind::Weapon).into_iter().chain([
            IconKind::Armor,
            IconKind::Accessory,
            IconKind::Consumable,
            IconKind::Seal,
        ]);
        for (kind, name) in kinds.zip(all) {
            let picture = icons.get(kind).unwrap();
            assert_eq!(Some(picture.image), images.id(name), "{kind:?}");
            assert_eq!((picture.rect.w, picture.rect.h), (16, 16));
        }
    }

    #[test]
    fn a_build_without_the_pictures_has_no_icons() {
        let icons = from_source("ui/icons.ron", GOOD, &images(&[])).unwrap();
        assert!(icons.is_empty());
        assert_eq!(icons.get(IconKind::Seal), None);
        // One picture missing leaves that icon out, and only it.
        let icons = from_source("ui/icons.ron", GOOD, &images(&["ui/icons/bow.png"])).unwrap();
        assert!(icons.get(IconKind::Weapon(WeaponKind::Bow)).is_some());
        assert_eq!(icons.get(IconKind::Weapon(WeaponKind::Axe)), None);
    }

    #[test]
    fn a_weapon_kind_or_an_item_kind_without_an_icon_fails() {
        let no_bow = GOOD.replace(r#"Bow: "icons/bow.png","#, "");
        let errors = from_source("ui/icons.ron", &no_bow, &images(&[])).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0].to_string().contains("weapon kind Bow"),
            "{errors:?}"
        );
        let no_seal = GOOD.replace(r#"seal: "icons/seal.png","#, "");
        let errors = from_source("ui/icons.ron", &no_seal, &images(&[])).unwrap_err();
        assert!(errors[0].to_string().contains("seal"), "{errors:?}");
    }

    #[test]
    fn every_item_kind_maps_to_its_icon() {
        use trpg_core::item::{AccessoryDef, ConsumableDef, ConsumableEffect, SealDef, SealKind};
        let consumable = ItemDef::Consumable(ConsumableDef {
            name: "Vulnerary".to_owned(),
            effect: ConsumableEffect::HealFull,
            price: 0,
        });
        assert_eq!(IconKind::of(&consumable), IconKind::Consumable);
        let accessory = ItemDef::Accessory(AccessoryDef {
            name: "Ring".to_owned(),
            bonus: trpg_core::Stats::default(),
            price: 0,
        });
        assert_eq!(IconKind::of(&accessory), IconKind::Accessory);
        let seal = ItemDef::Seal(SealDef {
            name: "Seal".to_owned(),
            kind: SealKind::Reclass,
        });
        assert_eq!(IconKind::of(&seal), IconKind::Seal);
    }
}
