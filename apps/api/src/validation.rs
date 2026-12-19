//! Input rules shared by several features (names and descriptions). Rules of checks themselves
//! (targets, assertions) belong to the domain.

/// The longest name of a project or a check, in characters.
const MAX_NAME_CHARS: usize = 120;
/// The longest description, in characters.
const MAX_DESCRIPTION_CHARS: usize = 500;

/// A request value that breaks an input rule. Maps to `422 VALIDATION_FAILED`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ValidationError(pub String);

/// A trimmed name of 1 to 120 characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name(String);

impl Name {
    pub fn parse(field: &str, value: &str) -> Result<Self, ValidationError> {
        let trimmed = value.trim();
        let chars = trimmed.chars().count();
        if chars == 0 || chars > MAX_NAME_CHARS {
            return Err(ValidationError(format!(
                "{field} must have between 1 and {MAX_NAME_CHARS} characters"
            )));
        }
        Ok(Self(trimmed.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_string(self) -> String {
        self.0
    }
}

/// An optional description: trimmed, empty means none, at most 500 characters.
pub fn description(value: Option<&str>) -> Result<Option<String>, ValidationError> {
    let Some(trimmed) = value.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_DESCRIPTION_CHARS {
        return Err(ValidationError(format!(
            "description must have at most {MAX_DESCRIPTION_CHARS} characters"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_bounded() {
        assert_eq!(Name::parse("name", "  yRest  ").unwrap().as_str(), "yRest");
        assert!(Name::parse("name", "   ").is_err());
        assert!(Name::parse("name", &"x".repeat(121)).is_err());
    }

    #[test]
    fn an_empty_description_is_none() {
        assert_eq!(description(Some("  ")), Ok(None));
        assert_eq!(description(Some(" API ")), Ok(Some("API".to_owned())));
        assert!(description(Some(&"x".repeat(501))).is_err());
    }
}
