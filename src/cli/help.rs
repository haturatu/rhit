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
**Quick start**

* run `rhit` to analyze nginx logs from the standard location
* pass a file or directory to analyze other logs
* filter hits with `--date`, `--ip`, `--method`, `--path`, `--referer`, `--status`, `--time`
* choose displayed tables with `--fields`
* export matching lines with `--output tables|csv|json|raw`

**Field names**

`date`, `time`, `method`, `status`, `ip`, `ref`, `ua`, `path`

`ref` means `referer`
`ua` means `user agents`

Default fields: `date,status,ref,path`

Useful forms:
* `-f a` for all fields
* `-f +i` to add IP to the default set
* `-f +u` to add user agents to the default set
* `-f ua` to display only user agents

**Length**

`--length` controls how many entries are shown in limited tables:

* `-l 0` shows 5 entries
* `-l 1` shows 10 entries
* `-l 2` shows 40 entries
* `-l 3` shows 60 entries
* `-l 4` shows 80 entries
* `-l 5` shows 100 entries
* `-l 6` shows 120 entries

**Keys and output**

* `--key hits` sorts and draws histograms by hit count
* `--key bytes` sorts and draws histograms by sent bytes
* `--output tables` prints the usual summary tables
* `--output csv`, `json`, or `raw` exports matching log lines instead

**Filters**

* `--date`: one day, a range, before/after a date, or a precise time range
  Examples: `-d 2021/02/16`, `-d 2021/11/01-2021/12/25`, `-d '>2021/02/28'`
* `--time`: time in the day, in the log timezone
  Example: `-t '>19:30'`
* `--ip`: exact IP, negation, or string pattern
  Examples: `-i 35.180.167.230`, `-i '!35.180.167.230'`, `-i '^192'`
* `--method`: one method, negation, `none`, or `other`
  Examples: `-m GET`, `-m '!POST'`, `-m none`
* `--path`: substring, regex, negation, comma-separated conditions, or boolean expressions
  Examples: `-p blog`, `-p 'download.*exe$'`, `-p 'og | ( broot & !exe )'`
* `--referer`: same syntax as `--path`
* `--status`: exact code, class, range, or negation
  Examples: `-s 404`, `-s 4xx`, `-s 402-420`, `-s '4xx,!404'`

**Other options**

* `--changes` adds "more popular" and "less popular" trend tables
* `--all` keeps resource paths such as images, CSS, and scripts in path tables
* `--no-name-check` tries to open files even when their names don't look like nginx access logs
* `--silent-load` hides the file list and progress display while reading logs
* `--color auto|yes|no` controls styled output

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
        "Show more than the default 10 user agents",
        "rhit -f ua -l 2",
        "",
    );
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
