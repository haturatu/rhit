use {
    crate::args::*,
    clap::CommandFactory,
    termimad::{
        ansi,
        crossterm::style::{Attribute, Color},
        CompoundStyle,
    },
};

static INTRO_TEMPLATE: &str = r#"
**Rhit** analyzes your nginx access logs from the standard log format.

It reads your existing log files directly, including archived ones, and leaves no
database or temp files behind.

Complete documentation: *https://dystroy.org/rhit/*
"#;

static OVERVIEW_TEMPLATE: &str = r#"
**Common uses**

* filter hits to focus on one slice of traffic: `--date`, `--ip`, `--method`,
  `--path`, `--referer`, `--status`, `--time`
* choose which tables are displayed with `--fields`
* change the sorting key with `--key hits|bytes`
* make tables shorter or longer with `--length 0..6`
* show recent increases/decreases with `--changes`
* export matching lines with `--output tables|csv|json|raw`

**Field names**

`date`, `time`, `method`, `status`, `ip`, `ref`, `ua`, `path`

`ua` means `user agents`

Default fields: `date,status,ref,path`

**Notes**

* `rhit` opens logs from the standard nginx location. You can also pass a file or directory.
* only the standard nginx access log format is supported
* in shells, put filters containing `!`, `|`, `<`, or `>` between single quotes
"#;

static EXAMPLES_TEMPLATE: &str = r#"
**Examples**

${examples
* **${title}**: `${cmd}`
${comment}
}
"#;

pub fn print() {
    let mut printer = clap_help::Printer::new(Args::command())
        .with("introduction", INTRO_TEMPLATE)
        .without("author");
    let skin = printer.skin_mut();
    skin.headers[0].compound_style.set_fg(ansi(204));
    skin.italic = CompoundStyle::with_attr(Attribute::Underlined);
    skin.bold.set_fg(Color::AnsiValue(204));
    printer.template_keys_mut().push("overview");
    printer.template_keys_mut().push("examples");
    printer.set_template("overview", OVERVIEW_TEMPLATE);
    printer.set_template("examples", EXAMPLES_TEMPLATE);

    add_example(&mut printer, "Overview from standard logs", "rhit", "");
    add_example(
        &mut printer,
        "Inspect a specific directory",
        "rhit my/archived/logs",
        "",
    );
    add_example(
        &mut printer,
        "Focus on one status and the paths/referers behind it",
        "rhit -s 413 -f ref,path",
        "",
    );
    add_example(
        &mut printer,
        "See recent changes on blog traffic",
        "rhit -p blog -c",
        "",
    );
    add_example(&mut printer, "Display user agents", "rhit -f ua", "");
    add_example(
        &mut printer,
        "Sort by bytes instead of hits",
        "rhit -p download -k bytes",
        "",
    );
    add_example(
        &mut printer,
        "Export matching lines as JSON",
        "rhit -p 'download,!exe$' -o json",
        "",
    );

    printer.print_help();
}

fn add_example(printer: &mut clap_help::Printer, title: &str, cmd: &str, comment: &str) {
    let sub = printer.expander_mut().sub("examples");
    sub.set("title", title)
        .set("cmd", cmd)
        .set_md("comment", comment);
}
