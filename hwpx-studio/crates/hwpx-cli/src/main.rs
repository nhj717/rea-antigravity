use std::env;
use std::error::Error;
use std::fs;
use std::process;

use hwpx_core::{
    from_markdown, inspect_document_file, read_document_file, to_html, to_markdown,
    write_hwpx_file, write_pdf_file, Document,
};

type CliResult<T> = Result<T, Box<dyn Error>>;

struct CommandSpec {
    name: &'static str,
    min_args: usize,
    max_args: usize,
    run: fn(&[String]) -> CliResult<()>,
}

const COMMANDS: &[CommandSpec] = &[
    CommandSpec { name: "sample", min_args: 3, max_args: 3, run: |a| cmd_sample(&a[2]) },
    CommandSpec { name: "inspect", min_args: 3, max_args: 3, run: |a| cmd_inspect(&a[2]) },
    CommandSpec {
        name: "to-md",
        min_args: 3,
        max_args: 4,
        run: |a| cmd_export_text(&a[2], a.get(3).map(String::as_str), "Markdown", to_markdown),
    },
    CommandSpec {
        name: "to-html",
        min_args: 3,
        max_args: 4,
        run: |a| cmd_export_text(&a[2], a.get(3).map(String::as_str), "HTML", to_html),
    },
    CommandSpec { name: "from-md", min_args: 4, max_args: 4, run: |a| cmd_from_md(&a[2], &a[3]) },
    CommandSpec {
        name: "hwp-to-hwpx",
        min_args: 4,
        max_args: 4,
        run: |a| cmd_hwp_to_hwpx(&a[2], &a[3]),
    },
    CommandSpec { name: "to-pdf", min_args: 4, max_args: 4, run: |a| cmd_to_pdf(&a[2], &a[3]) },
];

fn usage() {
    eprintln!(
        "hwpx-cli — KS X 6101 (.hwpx) & HWP 5.0 (.hwp) document inspector & converter\n\
         \n\
         Usage:\n\
           hwpx-cli sample <out.hwpx>                  Create a sample Korean .hwpx document\n\
           hwpx-cli inspect <file.hwpx|file.hwp>       Inspect archive streams, metadata, and stats\n\
           hwpx-cli to-md <in.hwpx|in.hwp> [out.md]    Convert .hwpx or .hwp to Markdown\n\
           hwpx-cli to-html <in.hwpx|in.hwp> [out.html] Convert .hwpx or .hwp to HTML\n\
           hwpx-cli from-md <in.md> <out.hwpx>         Create .hwpx from Markdown\n\
           hwpx-cli hwp-to-hwpx <in.hwp> <out.hwpx>    Convert legacy HWP 5.0 (.hwp) to KS X 6101 (.hwpx)"
    );
}

fn dispatch(args: &[String]) -> Option<CliResult<()>> {
    let sub = args.get(1)?.as_str();
    let spec = COMMANDS
        .iter()
        .find(|c| c.name == sub && args.len() >= c.min_args && args.len() <= c.max_args)?;
    Some((spec.run)(args))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let Some(result) = dispatch(&args) else {
        usage();
        process::exit(1);
    };

    if let Err(err) = result {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}

fn cmd_sample(out_path: &str) -> CliResult<()> {
    let doc = Document::new_sample();
    write_hwpx_file(&doc, out_path)?;
    println!("Created sample KS X 6101 document: {out_path}");
    Ok(())
}

fn cmd_inspect(path: &str) -> CliResult<()> {
    let summary = inspect_document_file(path)?;
    let doc = read_document_file(path)?;
    let stats = doc.stats();

    println!("File: {path}");
    println!(
        "Mimetype: {} (first & Stored: {})",
        summary.mimetype.as_deref().unwrap_or("<missing>"),
        summary.mimetype_first_and_stored
    );
    println!("Title:    {}", doc.metadata.title);
    println!("Creator:  {}", doc.metadata.creator);
    println!("Language: {}", doc.metadata.language);
    println!(
        "Page:     {:.1}mm x {:.1}mm (margins L:{:.1} R:{:.1} T:{:.1} B:{:.1})",
        doc.page.width_mm,
        doc.page.height_mm,
        doc.page.margin_left_mm,
        doc.page.margin_right_mm,
        doc.page.margin_top_mm,
        doc.page.margin_bottom_mm
    );
    println!(
        "Stats:    {} paragraphs, {} tables, {} words, {} chars",
        stats.paragraphs, stats.tables, stats.words, stats.chars
    );
    if !doc.warnings.is_empty() {
        println!("Warnings:");
        for w in &doc.warnings {
            println!("  - {w}");
        }
    }
    println!("\nArchive entries ({}):", summary.entries.len());
    for entry in &summary.entries {
        println!(
            "  - {:<28} {:<8} {:>6} B -> {:>6} B",
            entry.name, entry.compression, entry.uncompressed_size, entry.compressed_size
        );
    }
    Ok(())
}

fn cmd_export_text(
    in_path: &str,
    out_path: Option<&str>,
    label: &str,
    convert: fn(&Document) -> String,
) -> CliResult<()> {
    let doc = read_document_file(in_path)?;
    let rendered = convert(&doc);
    if let Some(out) = out_path {
        fs::write(out, rendered)?;
        println!("Wrote {label} to {out}");
    } else {
        print!("{rendered}");
    }
    Ok(())
}

fn cmd_from_md(in_path: &str, out_path: &str) -> CliResult<()> {
    let md = fs::read_to_string(in_path)?;
    let doc = from_markdown(&md, in_path);
    write_hwpx_file(&doc, out_path)?;
    println!("Converted {in_path} -> {out_path}");
    Ok(())
}

fn cmd_hwp_to_hwpx(in_path: &str, out_path: &str) -> CliResult<()> {
    let doc = read_document_file(in_path)?;
    write_hwpx_file(&doc, out_path)?;
    println!("Converted legacy HWP 5.0 {in_path} -> KS X 6101 {out_path}");
    Ok(())
}

fn cmd_to_pdf(in_path: &str, out_path: &str) -> CliResult<()> {
    let doc = read_document_file(in_path)?;
    write_pdf_file(&doc, out_path)?;
    println!("Exported PDF 1.4 {in_path} -> {out_path}");
    Ok(())
}
