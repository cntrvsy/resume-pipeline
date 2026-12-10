use clap::Parser;
use color_eyre::Result;
use crossterm::event::{self, Event, KeyEventKind};
use ratatui::backend::TestBackend;
use ratatui::{DefaultTerminal, Terminal};
#[cfg(target_os = "linux")]
use std::ffi::OsString;
use std::fs;
#[cfg(target_os = "linux")]
use std::io::IsTerminal;

use resume_pipeline::app::{App, CurrentScreen};
use resume_pipeline::cli::{dump_preset_schema, Cli};
#[cfg(target_os = "linux")]
use resume_pipeline::desktop;
use resume_pipeline::models::SelectionPreset;
use resume_pipeline::pdf;
use resume_pipeline::ui::render_ui;

fn main() -> Result<()> {
    color_eyre::install()?;

    let cli = Cli::parse();

    #[cfg(target_os = "linux")]
    {
        if cli.install_desktop {
            let exe = desktop::resolve_self_exe()?;
            let paths = desktop::install_desktop_integration(&exe)?;
            println!(
                "Installed desktop entry: {}\nInstalled SVG icon:     {}\nInstalled PNG icons:    {}, {}",
                paths.desktop_file.display(),
                paths.svg_icon.display(),
                paths.png_256_icon.display(),
                paths.png_128_icon.display()
            );
            return Ok(());
        }

        if cli.uninstall_desktop {
            desktop::uninstall_desktop_integration()?;
            println!("Removed Resume Pipeline XDG desktop entry and icons.");
            return Ok(());
        }
    }

    let is_list = cli.list_items
        || cli.command.as_deref() == Some("list")
        || cli.command.as_deref() == Some("dump-data");

    // 1. Schema Dump Mode
    if cli.dump_schema {
        if cli.json {
            println!(
                "{}",
                serde_json::json!({
                    "status": "success",
                    "schema": dump_preset_schema()
                })
            );
        } else {
            println!("{}", dump_preset_schema());
        }
        return Ok(());
    }

    // 2. Data Item Listing Mode (--list-items / list / dump-data)
    if is_list {
        let app = App::new();
        if cli.json {
            println!("{}", serde_json::to_string_pretty(&app.data.list_items_json())?);
        } else {
            println!("{}", app.data.list_items_text());
        }
        return Ok(());
    }

    // 3. Load Master Data & Apply Presets
    let mut app = App::new();
    let mut report_opt = None;
    let mut loaded_preset: Option<SelectionPreset> = None;

    if let Some(ref preset_path) = cli.preset {
        let preset_str = fs::read_to_string(preset_path).map_err(|e| {
            color_eyre::eyre::eyre!("Could not read preset file at {:?}: {}", preset_path, e)
        })?;
        let preset: SelectionPreset = serde_yaml::from_str(&preset_str).map_err(|e| {
            color_eyre::eyre::eyre!("YAML Parsing error in preset {:?}: {}", preset_path, e)
        })?;

        let report = app.data.apply_preset(&preset);
        report_opt = Some(report);
        loaded_preset = Some(preset);
    }

    if let Some(ref job_title) = cli.job {
        app.data.job_title = Some(job_title.clone());
    }

    if let Some(ref company) = cli.company {
        app.data.target_company = Some(company.clone());
        if let Some(ref mut rep) = report_opt {
            rep.target_company = Some(company.clone());
        }
    }

    // 4. Dry-Run / Validation Flag (--validate / --check / --lint)
    if cli.validate || (cli.lint && cli.export.is_none() && !cli.dump_screen) {
        let mut report = report_opt.unwrap_or_default();
        if let Ok(telemetry) = pdf::inspect_layout(&app.data, cli.max_pages) {
            if telemetry.resume_overflow {
                report.warnings.push(format!(
                    "Resume page count ({}) exceeds maximum limit ({})",
                    telemetry.resume_pages,
                    telemetry.max_resume_pages.unwrap_or(telemetry.resume_pages)
                ));
            }
            if telemetry.cover_letter_overflow {
                report.warnings.push(format!(
                    "Cover Letter page count ({}) exceeds maximum limit ({})",
                    telemetry.cover_letter_pages.unwrap_or(1),
                    telemetry.max_cover_letter_pages.unwrap_or(1)
                ));
            }
            report.layout_telemetry = Some(telemetry);
        }

        if cli.lint {
            let lint_report = app.data.lint(loaded_preset.as_ref());
            for issue in &lint_report.issues {
                report.warnings.push(format!(
                    "[lint:{}] {}: {}",
                    issue.code, issue.field, issue.message
                ));
            }
            report.lint_report = Some(lint_report);
        }

        let status = if report.has_unmatched() {
            "failed"
        } else {
            "success"
        };

        if cli.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&report.to_json_value(status, None))?
            );
        } else {
            report.print_summary();
        }

        if report.has_unmatched() {
            std::process::exit(1);
        }
        return Ok(());
    }

    // 5. Dump TUI Screen Text Mode
    if cli.dump_screen {
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend)?;
        terminal.draw(|frame| render_ui(frame, &mut app))?;
        let buffer = terminal.backend().buffer();
        for y in 0..buffer.area.height {
            let mut line = String::new();
            for x in 0..buffer.area.width {
                if let Some(cell) = buffer.cell((x, y)) {
                    line.push_str(cell.symbol());
                }
            }
            println!("{}", line.trim_end());
        }
        return Ok(());
    }

    // 6. Non-Interactive Export Mode
    if let Some(ref export_path_arg) = cli.export {
        let doc_mode = cli.doc.to_lowercase();
        let has_cover_letter = app.data.cover_letter.is_some();

        let should_export_resume = match doc_mode.as_str() {
            "cover-letter" => false,
            _ => true,
        };

        let should_export_cover_letter = match doc_mode.as_str() {
            "cover-letter" | "both" => true,
            "resume" => false,
            _ => has_cover_letter, // "auto"
        };

        if doc_mode == "cover-letter" && !has_cover_letter {
            return Err(color_eyre::eyre::eyre!(
                "Document type 'cover-letter' was requested, but no cover_letter was found in the preset."
            ));
        }

        let mut generated_paths = Vec::new();

        if should_export_resume {
            let resume_path = pdf::generate_pdf_with_export(&app.data, Some(export_path_arg))?;
            generated_paths.push(("Resume", resume_path));
        }

        if should_export_cover_letter {
            if let Some(ref cl) = app.data.cover_letter {
                let cl_path = pdf::generate_cover_letter_pdf(&app.data, cl, Some(export_path_arg))?;
                generated_paths.push(("Cover Letter", cl_path));
            }
        }

        let mut report = report_opt.unwrap_or_default();
        if let Ok(telemetry) = pdf::inspect_layout(&app.data, cli.max_pages) {
            report.layout_telemetry = Some(telemetry);
        }

        let status = if report.has_unmatched() {
            "warning"
        } else {
            "success"
        };

        let primary_path = generated_paths.first().map(|(_, p)| p.as_str());

        if cli.json {
            let mut json_val = report.to_json_value(status, primary_path);
            if let Some(obj) = json_val.as_object_mut() {
                obj.insert(
                    "exported_documents".to_string(),
                    serde_json::json!(generated_paths
                        .iter()
                        .map(|(doc_type, path)| serde_json::json!({ "type": doc_type, "path": path }))
                        .collect::<Vec<_>>()),
                );
            }
            println!("{}", serde_json::to_string_pretty(&json_val)?);
        } else {
            if cli.preset.is_some() {
                report.print_summary();
            }
            if let Some(ref lt) = report.layout_telemetry {
                for (doc_type, path) in &generated_paths {
                    let page_info = match *doc_type {
                        "Resume" => format!(" ({} page{})", lt.resume_pages, if lt.resume_pages == 1 { "" } else { "s" }),
                        "Cover Letter" => lt.cover_letter_pages.map(|p| format!(" ({} page{})", p, if p == 1 { "" } else { "s" })).unwrap_or_default(),
                        _ => String::new(),
                    };
                    println!("Successfully generated {} PDF at: {}{}", doc_type, path, page_info);
                }
            } else {
                for (doc_type, path) in &generated_paths {
                    println!("Successfully generated {} PDF at: {}", doc_type, path);
                }
            }
        }
        return Ok(());
    }

    // If preset was applied in TUI mode
    if !cli.json {
        if let Some(ref report) = report_opt {
            report.print_summary();
        }
    }

    // 7. Interactive TUI Mode
    #[cfg(target_os = "linux")]
    {
        if cli.window || !std::io::stdin().is_terminal() {
            let forwarded: Vec<OsString> = std::env::args_os()
                .skip(1)
                .filter(|arg| arg != "--window")
                .collect();
            desktop::launch_in_dedicated_terminal(&forwarded)?;
            return Ok(());
        }
    }

    let mut terminal = ratatui::init();
    let app_result = run(&mut terminal, &mut app);
    ratatui::restore();
    app_result
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> Result<()> {
    while app.current_screen != CurrentScreen::Exiting {
        terminal.draw(|frame| render_ui(frame, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                app.handle_key_event(key.code);
            }
        }
    }
    Ok(())
}
