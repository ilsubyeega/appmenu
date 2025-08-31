use serde::{Deserialize, Serialize};
use zbus::zvariant::{Type, as_value};

/// As per `com.canonical.dbusmenu` definition.
#[derive(Debug, Default, Serialize, Deserialize, Type)]
#[zvariant(signature = "a{sv}")]
#[serde(default)]
pub struct DBusMenuProperties {
    /// Can be one of:
    /// - "standard": an item which can be clicked to trigger or show another menu
    /// - "separator": a visual divider between menu items
    /// - Other vendor specific types, such like `x-<vendor>-`.
    #[serde(with = "as_value", rename = "type", default = "string_standard")]
    pub menu_type: String,
    /// Text of the item, except:
    /// 1. Two consecutive underscore characters (__) are displayed as a single underscore.
    /// 2. Any remaining underscore characters are not displayed at all.
    /// 3. The first of those remaining underscore characters (unless it is the last character in the string) indicates that the following characters is the access key.
    #[serde(with = "as_value", default = "return_empty_string")]
    pub label: String,
    /// Whether the item can be activated or not.
    #[serde(with = "as_value", default = "return_bool_true")]
    pub enabled: bool,
    /// True if the item is visible in the menu.
    #[serde(with = "as_value", default = "return_bool_true")]
    pub visible: bool,
    /// Icon name of the item, following the freedesktop.org icon spec.
    #[serde(
        with = "as_value::optional",
        skip_serializing_if = "Option::is_none",
        rename = "icon-name"
    )]
    pub icon_name: Option<String>,
    /// PNG data of the icon.
    #[serde(
        with = "as_value::optional",
        skip_serializing_if = "Option::is_none",
        rename = "icon-data"
    )]
    pub icon_data: Option<Vec<u8>>,
    /// FIXME: I dont like this type
    /// The shortcut of the item.
    /// Each array represents the key press in the list of keypresses.
    /// Each list of strings contains a list of modifiers and then the key that is used.
    /// The modifier strings allowed are: `Control`, `Alt`, `Shift` and `Super`.
    ///
    /// - A simple shortcut like `Ctrl+S` is represented as: `[["Control", "S"]]`
    /// - A complex shortcut like `Ctrl+Q Alt+X` is represented as: `[["Control", "Q"], ["Alt", "X"]]`
    #[serde(with = "as_value::optional", skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<Vec<Vec<String>>>,
    /// If the item can be toggled, this property should be set to:
    /// - `checkmark`: Item is an independent toggleable item
    /// - `radio`: Item is part of a group where only one item can be toggled at the time.
    /// - `` (blank): Item cannot be toggled.
    #[serde(
        with = "as_value",
        rename = "toggle-type",
        default = "return_empty_string"
    )]
    pub toggle_type: String,
    /// TODO: this is defined as int at definition, probably want to reverify this type.
    /// Describe the current state of a "toggleable" item.
    /// Can be one of:
    /// - `0`: off
    /// - `1`: on
    /// - anything else: indeterminate
    ///
    /// Note:
    /// - The implementation does not itself handle ensuring that only one item in a radio group is set to `on` or that a group does not have `on` and `intermediate` items simultaneously; maintaing this policy is up to the toolkit wrappers.
    #[serde(
        with = "as_value",
        rename = "toggle-state",
        default = "return_i32_minus_one"
    )]
    pub toggle_state: i32,
    /// If the menu item has the children property,
    /// This property should be set to "submenu", Otherwise leave `` (blank text).
    #[serde(
        with = "as_value",
        rename = "children-display",
        default = "return_empty_string"
    )]
    pub children_display: String,
}
/*
    Due to https://github.com/serde-rs/serde/issues/368,
    we need to use a function pointer instead of a closure for the default values.
    Or it could be macro pointer, but i think that is more complex though.
*/
fn string_standard() -> String {
    "standard".to_string()
}

fn return_empty_string() -> String {
    String::new()
}

fn return_i32_minus_one() -> i32 {
    -1
}

fn return_bool_true() -> bool {
    true
}
