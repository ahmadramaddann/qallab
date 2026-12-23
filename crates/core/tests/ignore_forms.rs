//! WIN-7: a program listed in `ignore` in a form that matches nothing must be
//! understood or reported.
use qallap_core::settings::parse_settings;

#[test]
fn ignore_understands_or_reports_what_people_write() {
    let silent: Vec<&str> = [
        "ignore = a.exe، b.exe",
        "ignore = \"a.exe\"",
        "ignore = a",
        r"ignore = C:\x\a.exe",
    ]
    .into_iter()
    .filter(|line| {
        let (settings, bad) = parse_settings(line);
        bad.is_empty() && !settings.ignore.contains(&"a.exe".to_owned())
    })
    .collect();
    assert!(silent.is_empty(), "no effect and no warning: {silent:?}");
}

/// One bad name must not leave the others unprotected.
#[test]
fn the_good_names_on_a_line_with_a_bad_one_still_count() {
    let (settings, bad) = parse_settings("ignore = a, b.exe");
    assert_eq!(settings.ignore, ["b.exe"]);
    assert_eq!(bad, [1]);
}
