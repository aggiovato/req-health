//! The command line, as clap parses it. Only shapes and defaults here; turning the values into
//! domain rules (and rejecting invalid ones) is `check.rs`.
//!
//! Doc comments document the code, in English. The help users read is Spanish copy, so it lives
//! in explicit `about`/`help` attributes, never in doc comments (clap would show those instead).

use clap::{ArgAction, Parser, ValueEnum};

/// Arguments of `req-health-check`: the target, its rules and the timeout.
#[derive(Debug, Parser)]
#[command(
    name = "req-health-check",
    version,
    about = "Comprueba un endpoint HTTP una vez y explica el resultado regla por regla.",
    help_template = "{about}\n\nUso: {usage}\n\n{all-args}",
    override_usage = "req-health-check [OPCIONES] <URL>",
    next_help_heading = "Opciones",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct Args {
    /// Target URL, validated later by the domain (`TargetUrl`).
    #[arg(help = "URL a comprobar (http o https)", help_heading = "Argumentos")]
    pub url: String,

    /// HTTP method of the request.
    #[arg(
        short = 'X',
        long,
        value_name = "MÉTODO",
        value_enum,
        default_value_t = MethodArg::Get,
        hide_default_value = true,
        hide_possible_values = true,
        help = "Método HTTP: get (por defecto) o head"
    )]
    pub method: MethodArg,

    /// Allowed status codes; always present, so every check has a status rule.
    #[arg(
        short,
        long,
        value_name = "CÓDIGOS",
        value_delimiter = ',',
        default_value = "200",
        hide_default_value = true,
        help = "Códigos de estado permitidos, separados por comas (por defecto 200)"
    )]
    pub status: Vec<u16>,

    /// Requires a valid JSON body.
    #[arg(long, help = "Exige que el cuerpo sea JSON válido")]
    pub json: bool,

    /// JSON Pointers that must exist in the body.
    #[arg(
        long = "field",
        value_name = "PUNTERO",
        help = "Exige que exista el campo (JSON Pointer, p. ej. /data/0/id). Repetible"
    )]
    pub fields: Vec<String>,

    /// `POINTER=TYPE` pairs: the value at the pointer has that JSON type.
    #[arg(
        long = "field-type",
        value_name = "PUNTERO=TIPO",
        help = "Exige un tipo JSON en un campo (null, boolean, number, string, array, object). Repetible"
    )]
    pub field_types: Vec<String>,

    /// `POINTER=JSON` pairs: the value at the pointer equals that JSON value.
    #[arg(
        long = "field-equals",
        value_name = "PUNTERO=JSON",
        help = "Exige un valor exacto en un campo; los textos van entre comillas: /status='\"ok\"'. Repetible"
    )]
    pub field_values: Vec<String>,

    /// Required latency threshold: exceeding it fails the run.
    #[arg(
        long,
        value_name = "MS",
        help = "Falla si la operación HTTP tarda más de estos milisegundos"
    )]
    pub max_ms: Option<u64>,

    /// Warning latency threshold: exceeding it only marks the run as degraded.
    #[arg(
        long,
        value_name = "MS",
        help = "Advierte (sin fallar) si la operación HTTP tarda más de estos milisegundos"
    )]
    pub warn_ms: Option<u64>,

    /// Total time allowed for the HTTP operation, in milliseconds.
    #[arg(
        long,
        value_name = "MS",
        default_value_t = 10_000,
        hide_default_value = true,
        help = "Tiempo máximo total de la operación HTTP, en milisegundos (por defecto 10000)"
    )]
    pub timeout_ms: u64,

    /// Replaces clap's English `--help` flag with a Spanish description.
    #[arg(short, long, action = ArgAction::Help, help = "Muestra esta ayuda")]
    pub help: Option<bool>,

    /// Replaces clap's English `--version` flag with a Spanish description.
    #[arg(short = 'V', long, action = ArgAction::Version, help = "Muestra la versión")]
    pub version: Option<bool>,
}

/// The methods the CLI accepts; mapped to the domain's `HttpMethod` in `check.rs`.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum MethodArg {
    Get,
    Head,
}
