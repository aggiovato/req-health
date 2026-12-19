//! Turns parsed arguments into a check: a target, its assertions and the runner's limits. Every
//! value is validated by the domain type it becomes.

use std::time::Duration;

use req_health_domain::{
    assertion::{
        Assertion, AssertionError, AssertionKind, AssertionSet, JsonPointer, JsonType,
        LatencyThreshold, StatusSet,
    },
    definition::Definition,
    target::{HttpMethod, Target, TargetError, TargetUrl},
};
use req_health_runner::Limits;
use serde_json::Value;

use crate::args::{Args, MethodArg};

/// Everything one run of the CLI needs.
#[derive(Debug)]
pub struct Check {
    pub definition: Definition,
    pub limits: Limits,
}

/// An argument that cannot become part of a check. The domain's errors are worded here, in the
/// CLI's language; the domain itself stays language-neutral.
#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    #[error("{}", target_message(.0))]
    Target(#[from] TargetError),
    #[error("{}", assertion_message(.0))]
    Assertion(#[from] AssertionError),
    #[error("{0:?} debe tener la forma PUNTERO=VALOR")]
    MissingEquals(String),
    #[error(
        "el valor de {pointer} no es JSON válido ({value:?}); los textos van entre comillas: '\"ok\"'"
    )]
    InvalidJsonValue { pointer: String, value: String },
    #[error("el timeout debe ser mayor que cero")]
    ZeroTimeout,
}

impl TryFrom<Args> for Check {
    type Error = CheckError;

    fn try_from(args: Args) -> Result<Self, Self::Error> {
        if args.timeout_ms == 0 {
            return Err(CheckError::ZeroTimeout);
        }
        let target = Target {
            method: method_of(args.method),
            url: TargetUrl::parse(&args.url)?,
        };
        let limits = Limits {
            timeout: Duration::from_millis(args.timeout_ms),
            ..Limits::default()
        };
        Ok(Self {
            definition: Definition {
                target,
                assertions: assertions_of(&args)?,
            },
            limits,
        })
    }
}

fn target_message(error: &TargetError) -> String {
    match error {
        TargetError::Malformed(reason) => format!("la URL no es válida ({reason})"),
        TargetError::UnsupportedScheme(scheme) => {
            format!("solo se pueden comprobar URLs http o https, no {scheme:?}")
        }
        TargetError::MissingHost => "la URL no tiene host".to_owned(),
        TargetError::Credentials => {
            "la URL no puede llevar usuario ni contraseña (user:pass@host)".to_owned()
        }
    }
}

fn assertion_message(error: &AssertionError) -> String {
    match error {
        AssertionError::EmptyStatusSet => "indica al menos un código de estado".to_owned(),
        AssertionError::InvalidStatus(code) => format!("{code} no es un código HTTP (100–599)"),
        AssertionError::InvalidPointer(pointer) => {
            format!("{pointer:?} no es un JSON Pointer: debe empezar por «/» (p. ej. /data/0/id)")
        }
        AssertionError::ZeroThreshold => "el umbral de latencia debe ser mayor que cero".to_owned(),
        AssertionError::UnknownJsonType(name) => {
            format!("{name:?} no es un tipo JSON (null, boolean, number, string, array, object)")
        }
        AssertionError::NoAssertions => "indica al menos una regla".to_owned(),
        AssertionError::TooManyAssertions { max } => {
            format!("una comprobación admite como mucho {max} reglas")
        }
    }
}

fn method_of(method: MethodArg) -> HttpMethod {
    match method {
        MethodArg::Get => HttpMethod::Get,
        MethodArg::Head => HttpMethod::Head,
    }
}

/// The assertions in a stable order: status, JSON, fields, types, values, latency. The status rule
/// is always there: the codes given, or the domain's default.
fn assertions_of(args: &Args) -> Result<AssertionSet, CheckError> {
    let status = if args.status.is_empty() {
        StatusSet::default()
    } else {
        StatusSet::new(args.status.iter().copied())?
    };
    let mut assertions = vec![Assertion::required(AssertionKind::StatusIn(status))];
    if args.json {
        assertions.push(Assertion::required(AssertionKind::BodyIsJson));
    }
    for field in &args.fields {
        let pointer = JsonPointer::try_from(field.as_str())?;
        assertions.push(Assertion::required(AssertionKind::FieldExists(pointer)));
    }
    for spec in &args.field_types {
        let (pointer, name) = split_pair(spec)?;
        let expected: JsonType = name.parse()?;
        assertions.push(Assertion::required(AssertionKind::FieldType {
            pointer,
            expected,
        }));
    }
    for spec in &args.field_values {
        let (pointer, raw) = split_pair(spec)?;
        let expected: Value =
            serde_json::from_str(raw).map_err(|_| CheckError::InvalidJsonValue {
                pointer: pointer.to_string(),
                value: raw.to_owned(),
            })?;
        assertions.push(Assertion::required(AssertionKind::FieldEquals {
            pointer,
            expected,
        }));
    }
    if let Some(millis) = args.max_ms {
        assertions.push(Assertion::required(AssertionKind::MaxDuration(threshold(
            millis,
        )?)));
    }
    if let Some(millis) = args.warn_ms {
        assertions.push(Assertion::warning(AssertionKind::MaxDuration(threshold(
            millis,
        )?)));
    }
    Ok(AssertionSet::new(assertions)?)
}

/// Splits `POINTER=VALUE` at the first `=` (a pointer never contains one unescaped).
fn split_pair(spec: &str) -> Result<(JsonPointer, &str), CheckError> {
    let (pointer, value) = spec
        .split_once('=')
        .ok_or_else(|| CheckError::MissingEquals(spec.to_owned()))?;
    Ok((JsonPointer::try_from(pointer)?, value))
}

fn threshold(millis: u64) -> Result<LatencyThreshold, AssertionError> {
    LatencyThreshold::new(Duration::from_millis(millis))
}

#[cfg(test)]
mod tests {
    use clap::Parser as _;
    use serde_json::json;

    use super::*;

    fn check(line: &[&str]) -> Result<Check, CheckError> {
        let args =
            Args::try_parse_from(std::iter::once("req-health-check").chain(line.iter().copied()))
                .expect("arguments parse");
        Check::try_from(args)
    }

    #[test]
    fn defaults_to_a_get_expecting_200() {
        let check = check(&["https://api.example.com/products"]).unwrap();
        assert_eq!(check.definition.target.method, HttpMethod::Get);
        assert_eq!(
            check.definition.assertions.as_slice(),
            [Assertion::required(AssertionKind::StatusIn(
                StatusSet::new([200]).unwrap()
            ))]
        );
        assert_eq!(check.limits, Limits::default());
    }

    #[test]
    fn builds_every_rule_in_order() {
        let check = check(&[
            "http://127.0.0.1:3000/products",
            "--status",
            "200,204",
            "--json",
            "--field",
            "/data",
            "--field-type",
            "/data=array",
            "--field-equals",
            "/meta/page=1",
            "--max-ms",
            "2000",
            "--warn-ms",
            "500",
        ])
        .unwrap();

        let assertions = check.definition.assertions.as_slice();
        assert_eq!(assertions.len(), 7);
        assert_eq!(
            assertions[4].kind,
            AssertionKind::FieldEquals {
                pointer: JsonPointer::try_from("/meta/page").unwrap(),
                expected: json!(1),
            }
        );
        assert_eq!(
            assertions[6].severity,
            req_health_domain::assertion::Severity::Warning
        );
    }

    #[test]
    fn rejects_a_text_value_without_quotes() {
        let error = check(&["http://localhost/", "--field-equals", "/status=ok"]).unwrap_err();
        assert!(matches!(error, CheckError::InvalidJsonValue { .. }));
    }

    #[test]
    fn rejects_a_pointer_without_slash() {
        let error = check(&["http://localhost/", "--field", "data"]).unwrap_err();
        assert!(matches!(
            error,
            CheckError::Assertion(AssertionError::InvalidPointer(_))
        ));
    }
}
