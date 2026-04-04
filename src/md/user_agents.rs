use {super::*, crate::*};

pub fn print_user_agents(
    log_lines: &[LogLine],
    printer: &Printer,
    trend_computer: Option<&TrendComputer>,
) {
    let limit = match printer.detail_level {
        0 => 5,
        1 => 10,
        l => l * 20,
    };
    let section = Section {
        groups_name: "user agents",
        group_key: "user agent",
        view: View::Limited(limit),
        changes: true,
    };
    printer.print_groups(
        &section,
        log_lines,
        |line| line.user_agent.len() > 1,
        |line| &line.user_agent,
        trend_computer,
    );
}
