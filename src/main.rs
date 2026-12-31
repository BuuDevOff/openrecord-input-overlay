//! Started by OpenRecord, without arguments, it is the plugin. Started by
//! hand, it helps to make a layout.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use input_overlay::app;
use input_overlay::draw::{Painter, Shown};
use input_overlay::layout::{schema, BuiltIn, Layout};
use input_overlay::settings::Settings;
use openrecord_plugin_kit::sdk::SdkError;

const HELP: &str = "OR Input Overlay is a plugin of OpenRecord. By hand, it helps to make a layout:

  input-overlay --export <name> [iso]      write a layout of the plugin: full, sixty,
                                           gaming, gaming-mouse, mouse, gamepad-a, gamepad-b
  input-overlay --check <file>             tell whether a file is a layout
  input-overlay --picture <file> <png>     draw a layout at rest
  input-overlay --schema                   write the JSON Schema of the format
";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.is_empty() {
        return match app::run(io::stdin().lock(), io::stdout().lock()) {
            Ok(()) | Err(SdkError::Shutdown) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    match by_hand(&arguments.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(text) => {
            // A closed pipe is not worth a message.
            let _ = io::stdout().write_all(text.as_bytes());
            ExitCode::SUCCESS
        }
        Err(text) => {
            eprintln!("{text}");
            ExitCode::FAILURE
        }
    }
}

fn by_hand(arguments: &[&str]) -> Result<String, String> {
    let read = |file: &str| -> Result<Layout, String> {
        app::read_file(Path::new(file)).map_err(|error| format!("{file}: {error}"))
    };
    match arguments {
        ["--export", name, rest @ ..] if rest.is_empty() || rest == ["iso"] => BuiltIn::of(name)
            .map(|one| one.file(!rest.is_empty()).to_owned())
            .ok_or_else(|| format!("no layout is named {name}\n\n{HELP}")),
        ["--check", file] => {
            let layout = read(file)?;
            Ok(format!(
                "{}: {} items, good\n",
                layout.name,
                layout.items.len()
            ))
        }
        ["--picture", file, png] => {
            let layout = read(file)?;
            let shown = Shown {
                looks: vec![Default::default(); layout.items.len()],
                ..Shown::default()
            };
            let mut painter =
                Painter::new(layout, Settings::default()).ok_or("the picture is too large")?;
            painter.show(shown);
            painter
                .save(Path::new(png))
                .map_err(|error| format!("{png}: {error}"))?;
            Ok(String::new())
        }
        ["--schema"] => Ok(format!(
            "{}\n",
            serde_json::to_string_pretty(&schema()).unwrap_or_default()
        )),
        ["--help"] => Ok(HELP.to_owned()),
        _ => Err(HELP.to_owned()),
    }
}
