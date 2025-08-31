use zbus::zvariant;

/// The name of a property in the dbusmenu interface definition.
/// IF you looking with a inner value, See [`DBusMenuPropertyWithValue`].
pub enum DBusMenuPropertyName {
    Type,
    Label,
    Enabled,
    Visible,
    IconName,
    IconData,
    Shortcut,
    ToggleType,
    ToggleState,
    ChildrenDisplay,
    Unknown(String)
}

impl TryInto<DBusMenuPropertyName> for &str {
    type Error = ();

    fn try_into(self) -> Result<DBusMenuPropertyName, Self::Error> {
        match self {
            "type" => Ok(DBusMenuPropertyName::Type),
            "label" => Ok(DBusMenuPropertyName::Label),
            "enabled" => Ok(DBusMenuPropertyName::Enabled),
            "visible" => Ok(DBusMenuPropertyName::Visible),
            "icon-name" => Ok(DBusMenuPropertyName::IconName),
            "icon-data" => Ok(DBusMenuPropertyName::IconData),
            "shortcut" => Ok(DBusMenuPropertyName::Shortcut),
            "toggle-type" => Ok(DBusMenuPropertyName::ToggleType),
            "toggle-state" => Ok(DBusMenuPropertyName::ToggleState),
            "children-display" => Ok(DBusMenuPropertyName::ChildrenDisplay),
            other => Ok(DBusMenuPropertyName::Unknown(other.to_string()))
        }
    }
}

impl From<&DBusMenuPropertyName> for String {
    fn from(name: &DBusMenuPropertyName) -> Self {
        match name {
            DBusMenuPropertyName::Type => "type".to_string(),
            DBusMenuPropertyName::Label => "label".to_string(),
            DBusMenuPropertyName::Enabled => "enabled".to_string(),
            DBusMenuPropertyName::Visible => "visible".to_string(),
            DBusMenuPropertyName::IconName => "icon-name".to_string(),
            DBusMenuPropertyName::IconData => "icon-data".to_string(),
            DBusMenuPropertyName::Shortcut => "shortcut".to_string(),
            DBusMenuPropertyName::ToggleType => "toggle-type".to_string(),
            DBusMenuPropertyName::ToggleState => "toggle-state".to_string(),
            DBusMenuPropertyName::ChildrenDisplay => "children-display".to_string(),
            DBusMenuPropertyName::Unknown(other) => other.clone()
        }
    }
}
/// The value of a property in the dbusmenu interface definition.
/// If you are looking for a property name, see [`DBusMenuPropertyName`].
pub enum DBusMenuPropertyWithValue{
    Type(String),
    Label(String),
    Enabled(bool),
    Visible(bool),
    IconName(Option<String>),
    IconData(Option<Vec<u8>>),
    Shortcut(Option<Vec<Vec<String>>>),
    ToggleType(Option<String>),
    ToggleState(i32),
    ChildrenDisplay(String),
    Unknown {
        key: String,
        value: zvariant::OwnedValue
    }
}

impl From<DBusMenuPropertyWithValue> for DBusMenuPropertyName {
    fn from(value: DBusMenuPropertyWithValue) -> Self {
        match value {
            DBusMenuPropertyWithValue::Type(_) => DBusMenuPropertyName::Type,
            DBusMenuPropertyWithValue::Label(_) => DBusMenuPropertyName::Label,
            DBusMenuPropertyWithValue::Enabled(_) => DBusMenuPropertyName::Enabled,
            DBusMenuPropertyWithValue::Visible(_) => DBusMenuPropertyName::Visible,
            DBusMenuPropertyWithValue::IconName(_) => DBusMenuPropertyName::IconName,
            DBusMenuPropertyWithValue::IconData(_) => DBusMenuPropertyName::IconData,
            DBusMenuPropertyWithValue::Shortcut(_) => DBusMenuPropertyName::Shortcut,
            DBusMenuPropertyWithValue::ToggleType(_) => DBusMenuPropertyName::ToggleType,
            DBusMenuPropertyWithValue::ToggleState(_) => DBusMenuPropertyName::ToggleState,
            DBusMenuPropertyWithValue::ChildrenDisplay(_) => DBusMenuPropertyName::ChildrenDisplay,
            DBusMenuPropertyWithValue::Unknown { key, value: _ } => DBusMenuPropertyName::Unknown(key),
        }
    }
}