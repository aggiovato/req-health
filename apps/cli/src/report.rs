//! The human report, in Spanish: the request, the outcome, then one line per rule. States carry a
//! symbol and a word, never only a colour (there is no colour at all).

use std::{fmt::Write as _, time::Duration};

use req_health_domain::{
    assertion::{Assertion, AssertionKind, Severity},
    evaluation::{Evaluation, Mismatch, Outcome, Verdict},
    observation::{FailureKind, Observation},
    target::Target,
};

/// The whole report, ending with a newline.
pub fn render(target: &Target, observation: &Observation, evaluation: &Evaluation) -> String {
    let mut report = format!("{} {}\n", target.method, target.url);
    let _ = writeln!(report, "{}", summary(observation, evaluation.outcome));
    if let Observation::Failure(failure) = observation {
        let _ = writeln!(report, "Detalle: {}", failure.detail);
    }
    report.push('\n');
    for result in &evaluation.results {
        let _ = writeln!(
            report,
            "  {} {} → {}",
            symbol(&result.verdict, result.assertion.severity),
            rule(&result.assertion),
            verdict(&result.verdict)
        );
    }
    report
}

/// `Resultado: CORRECTA · 200 · 126 ms`, or the failure category when there was no response.
fn summary(observation: &Observation, outcome: Outcome) -> String {
    let label = match outcome {
        Outcome::Passed { warnings: 0 } => "CORRECTA".to_owned(),
        Outcome::Passed { warnings: 1 } => "CORRECTA con 1 advertencia".to_owned(),
        Outcome::Passed { warnings } => format!("CORRECTA con {warnings} advertencias"),
        Outcome::Failed => "FALLIDA".to_owned(),
        Outcome::Error(kind) => format!("ERROR ({})", failure_kind(kind)),
    };
    let duration = millis(observation.duration());
    match observation {
        Observation::Response(response) => {
            format!("Resultado: {label} · HTTP {} · {duration}", response.status)
        }
        Observation::Failure(_) => format!("Resultado: {label} · {duration}"),
    }
}

/// ✓ met · ✗ broken required rule · ! broken warning · – not evaluable.
fn symbol(verdict: &Verdict, severity: Severity) -> char {
    match (verdict, severity) {
        (Verdict::Passed, _) => '✓',
        (Verdict::Failed(_), Severity::Error) => '✗',
        (Verdict::Failed(_), Severity::Warning) => '!',
        (Verdict::NotEvaluable(_), _) => '–',
    }
}

/// What the rule requires.
fn rule(assertion: &Assertion) -> String {
    let text = match &assertion.kind {
        AssertionKind::StatusIn(allowed) => {
            let codes: Vec<String> = allowed.codes().iter().map(u16::to_string).collect();
            format!("código HTTP en [{}]", codes.join(", "))
        }
        AssertionKind::BodyIsJson => "el cuerpo es JSON válido".to_owned(),
        AssertionKind::FieldExists(pointer) => format!("existe {pointer}"),
        AssertionKind::FieldType { pointer, expected } => {
            format!("{pointer} es de tipo {expected}")
        }
        AssertionKind::FieldEquals { pointer, expected } => format!("{pointer} vale {expected}"),
        AssertionKind::MaxDuration(threshold) => {
            format!("tarda como máximo {}", millis(threshold.limit()))
        }
    };
    match assertion.severity {
        Severity::Error => text,
        Severity::Warning => format!("{text} (advertencia)"),
    }
}

/// What was observed for the rule.
fn verdict(verdict: &Verdict) -> String {
    match verdict {
        Verdict::Passed => "cumple".to_owned(),
        Verdict::NotEvaluable(kind) => format!("no evaluable: {}", failure_kind(*kind)),
        Verdict::Failed(mismatch) => match mismatch {
            Mismatch::StatusNotAllowed { actual } => format!("se recibió {actual}"),
            Mismatch::BodyNotJson => "el cuerpo no es JSON válido".to_owned(),
            Mismatch::FieldMissing => "el campo no existe".to_owned(),
            Mismatch::WrongType { actual } => format!("es de tipo {actual}"),
            Mismatch::ValueMismatch { actual } => format!("vale {actual}"),
            Mismatch::TooSlow { actual } => format!("tardó {}", millis(*actual)),
        },
    }
}

fn failure_kind(kind: FailureKind) -> &'static str {
    match kind {
        FailureKind::Timeout => "tiempo de espera agotado",
        FailureKind::Dns => "no se pudo resolver el nombre del host",
        FailureKind::Connection => "no se pudo conectar",
        FailureKind::Tls => "error de TLS o certificado",
        FailureKind::BodyTooLarge => "respuesta demasiado grande",
        FailureKind::Other => "error de la petición",
    }
}

/// Whole milliseconds from 10 ms up; one decimal below, so a fast local call reads `0.4 ms`, not
/// `0 ms`, and a breach of a tiny threshold is visible.
fn millis(duration: Duration) -> String {
    let millis = duration.as_secs_f64() * 1000.0;
    if millis < 10.0 {
        format!("{millis:.1} ms")
    } else {
        format!("{millis:.0} ms")
    }
}

#[cfg(test)]
mod tests {
    use req_health_domain::{
        assertion::{JsonPointer, LatencyThreshold, StatusSet},
        evaluation::evaluate,
        observation::{ObservedResponse, TransportFailure},
        target::{HttpMethod, TargetUrl},
    };

    use super::*;

    fn target() -> Target {
        Target {
            method: HttpMethod::Get,
            url: TargetUrl::parse("https://api.example.com/health").unwrap(),
        }
    }

    fn assertions() -> Vec<Assertion> {
        vec![
            Assertion::required(AssertionKind::StatusIn(StatusSet::new([200]).unwrap())),
            Assertion::required(AssertionKind::FieldExists(
                JsonPointer::try_from("/data").unwrap(),
            )),
            Assertion::warning(AssertionKind::MaxDuration(
                LatencyThreshold::new(Duration::from_millis(500)).unwrap(),
            )),
        ]
    }

    #[test]
    fn short_durations_keep_one_decimal() {
        assert_eq!(millis(Duration::from_micros(1_400)), "1.4 ms");
        assert_eq!(millis(Duration::from_micros(126_400)), "126 ms");
    }

    #[test]
    fn reports_each_rule_with_its_symbol() {
        let observation = Observation::Response(ObservedResponse {
            status: 200,
            duration: Duration::from_millis(842),
            body: br#"{"items":[]}"#.to_vec(),
        });
        let report = render(
            &target(),
            &observation,
            &evaluate(&assertions(), &observation),
        );

        assert!(report.starts_with("GET https://api.example.com/health\n"));
        assert!(report.contains("Resultado: FALLIDA · HTTP 200 · 842 ms"));
        assert!(report.contains("✓ código HTTP en [200] → cumple"));
        assert!(report.contains("✗ existe /data → el campo no existe"));
        assert!(report.contains("! tarda como máximo 500 ms (advertencia) → tardó 842 ms"));
    }

    #[test]
    fn reports_a_transport_failure_without_inventing_a_status() {
        let observation = Observation::Failure(TransportFailure {
            kind: FailureKind::Timeout,
            duration: Duration::from_millis(10_000),
            detail: "no complete response within 10000 ms".to_owned(),
        });
        let report = render(
            &target(),
            &observation,
            &evaluate(&assertions(), &observation),
        );

        assert!(report.contains("Resultado: ERROR (tiempo de espera agotado) · 10000 ms"));
        assert!(!report.contains("· HTTP"), "no status code was received");
        assert!(report.contains("– código HTTP en [200] → no evaluable: tiempo de espera agotado"));
    }
}
