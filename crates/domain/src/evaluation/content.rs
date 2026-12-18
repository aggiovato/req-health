//! Content rules on a JSON body: it parses, and a pointer has a value, a type or an exact value.
//! The body is parsed at most once per evaluation, however many rules read it. A rule about a
//! field fails when the body is not JSON: the field cannot be there.

use std::cell::OnceCell;

use serde_json::Value;

use super::{Mismatch, Verdict};
use crate::assertion::{JsonPointer, JsonType};

/// The response body, parsed as JSON on first use.
pub(super) struct JsonBody<'a> {
    bytes: &'a [u8],
    parsed: OnceCell<Option<Value>>,
}

impl<'a> JsonBody<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            parsed: OnceCell::new(),
        }
    }

    /// The parsed document, or `None` when the body is not JSON.
    fn document(&self) -> Option<&Value> {
        self.parsed
            .get_or_init(|| serde_json::from_slice(self.bytes).ok())
            .as_ref()
    }

    /// The value at `pointer`, or the mismatch that prevents reading it.
    fn field(&self, pointer: &JsonPointer) -> Result<&Value, Mismatch> {
        let document = self.document().ok_or(Mismatch::BodyNotJson)?;
        document
            .pointer(pointer.as_str())
            .ok_or(Mismatch::FieldMissing)
    }
}

pub(super) fn judge_is_json(body: &JsonBody<'_>) -> Verdict {
    match body.document() {
        Some(_) => Verdict::Passed,
        None => Verdict::Failed(Mismatch::BodyNotJson),
    }
}

pub(super) fn judge_exists(body: &JsonBody<'_>, pointer: &JsonPointer) -> Verdict {
    match body.field(pointer) {
        Ok(_) => Verdict::Passed,
        Err(mismatch) => Verdict::Failed(mismatch),
    }
}

pub(super) fn judge_type(
    body: &JsonBody<'_>,
    pointer: &JsonPointer,
    expected: JsonType,
) -> Verdict {
    match body.field(pointer) {
        Ok(value) if JsonType::of(value) == expected => Verdict::Passed,
        Ok(value) => Verdict::Failed(Mismatch::WrongType {
            actual: JsonType::of(value),
        }),
        Err(mismatch) => Verdict::Failed(mismatch),
    }
}

pub(super) fn judge_equals(
    body: &JsonBody<'_>,
    pointer: &JsonPointer,
    expected: &Value,
) -> Verdict {
    match body.field(pointer) {
        Ok(value) if value == expected => Verdict::Passed,
        Ok(value) => Verdict::Failed(Mismatch::ValueMismatch {
            actual: value.clone(),
        }),
        Err(mismatch) => Verdict::Failed(mismatch),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn pointer(path: &str) -> JsonPointer {
        JsonPointer::try_from(path).unwrap()
    }

    #[test]
    fn invalid_json_fails_the_json_rule() {
        let body = JsonBody::new(b"<html>oops</html>");
        assert_eq!(judge_is_json(&body), Verdict::Failed(Mismatch::BodyNotJson));
    }

    #[test]
    fn field_rules_fail_when_the_body_is_not_json() {
        let body = JsonBody::new(b"not json");
        assert_eq!(
            judge_exists(&body, &pointer("/data")),
            Verdict::Failed(Mismatch::BodyNotJson)
        );
    }

    #[test]
    fn nested_field_is_found_by_pointer() {
        let body = JsonBody::new(br#"{"data":[{"id":7}]}"#);
        assert_eq!(judge_exists(&body, &pointer("/data/0/id")), Verdict::Passed);
        assert_eq!(
            judge_exists(&body, &pointer("/data/1")),
            Verdict::Failed(Mismatch::FieldMissing)
        );
    }

    #[test]
    fn type_rule_reports_the_type_found() {
        let body = JsonBody::new(br#"{"data":{"items":[]}}"#);
        assert_eq!(
            judge_type(&body, &pointer("/data/items"), JsonType::Array),
            Verdict::Passed
        );
        assert_eq!(
            judge_type(&body, &pointer("/data"), JsonType::Array),
            Verdict::Failed(Mismatch::WrongType {
                actual: JsonType::Object
            })
        );
    }

    #[test]
    fn equality_rule_reports_the_value_found() {
        let body = JsonBody::new(br#"{"status":"degraded"}"#);
        assert_eq!(
            judge_equals(&body, &pointer("/status"), &json!("ok")),
            Verdict::Failed(Mismatch::ValueMismatch {
                actual: json!("degraded")
            })
        );
    }
}
