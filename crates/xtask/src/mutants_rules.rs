//! A rule of `.cargo/mutants.toml` (ticket 0199): `cargo mutants` leaves
//! out a module behind `#[cfg(test)]`, but not one behind a compound
//! `cfg(all(test, …))`, so every module file declared that way is listed
//! in `exclude_globs`. #801 lost a whole round of shards to `lab()` in
//! `range_contrast_tests.rs`, one such module.

/// The files of the modules `path` declares behind `cfg(all(test, …))`
/// (`mod name;`, any visibility), as `<dir>/<name>.rs` from `path`: a
/// `lib.rs`, `main.rs` or `mod.rs` holds its modules beside it, any other
/// file in the folder of its own name. An inline `mod name { … }` has no
/// file of its own and is not listed.
pub fn compound_test_modules(path: &str, text: &str) -> Vec<String> {
    let mut modules = Vec::new();
    let mut under_compound_test = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with("#[") {
            let squashed: String = line.chars().filter(|c| !c.is_whitespace()).collect();
            under_compound_test |= squashed.starts_with("#[cfg(all(test,");
            continue;
        }
        if under_compound_test && let Some(name) = declared_module(line) {
            modules.push(module_file(path, name));
        }
        under_compound_test = false;
    }
    modules
}

/// The name of the module `line` declares without a body (`pub(crate) mod x;`).
fn declared_module(line: &str) -> Option<&str> {
    let rest = line.split_once("mod ")?.1;
    let name = rest.strip_suffix(';')?.trim();
    let visibility = line.split_once("mod ")?.0.trim();
    (visibility.is_empty() || visibility.starts_with("pub")).then_some(name)
}

fn module_file(path: &str, name: &str) -> String {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    let stem = file.trim_end_matches(".rs");
    let folder = if matches!(stem, "lib" | "main" | "mod") {
        dir.to_owned()
    } else {
        format!("{dir}/{stem}")
    };
    format!("{folder}/{name}.rs")
}

/// The strings of `mutants.toml`'s `exclude_globs = [ … ]` list.
pub fn exclude_globs(toml: &str) -> Vec<String> {
    let Some((_, rest)) = toml.split_once("exclude_globs = [") else {
        return Vec::new();
    };
    let list = rest.split_once(']').map_or(rest, |(list, _)| list);
    list.lines()
        .map(|line| line.split_once('#').map_or(line, |(code, _)| code))
        .flat_map(|line| line.split(','))
        .map(|item| item.trim().trim_matches('"'))
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Whether `glob` (a path, or a folder ending in `/**`) covers `file`.
fn covers(glob: &str, file: &str) -> bool {
    match glob.strip_suffix("/**") {
        Some(folder) => file.starts_with(&format!("{folder}/")),
        None => glob == file,
    }
}

/// The `modules` no glob of `globs` covers.
pub fn not_excluded(modules: &[String], globs: &[String]) -> Vec<String> {
    modules
        .iter()
        .filter(|module| !globs.iter().any(|glob| covers(glob, module)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP_VIEW: &str = "pub mod edges;
#[cfg(all(test, feature = \"std\"))]
mod range_contrast_tests;
pub mod scene;
#[cfg(test)]
mod plain_tests;
#[cfg(all(test, feature = \"std\"))]
mod tests {
}
";

    #[test]
    fn a_compound_test_module_file_is_found_beside_its_parent() {
        assert_eq!(
            compound_test_modules("crates/ui/src/map_view.rs", MAP_VIEW),
            ["crates/ui/src/map_view/range_contrast_tests.rs"]
        );
        assert_eq!(
            compound_test_modules("crates/ui/src/lib.rs", MAP_VIEW),
            ["crates/ui/src/range_contrast_tests.rs"]
        );
        assert_eq!(
            compound_test_modules("crates/ui/src/battle/mod.rs", MAP_VIEW),
            ["crates/ui/src/battle/range_contrast_tests.rs"]
        );
    }

    #[test]
    fn spacing_visibility_and_stacked_attributes_still_count() {
        let text =
            "#[cfg( all( test, feature = \"std\" ) )]\n#[allow(dead_code)]\npub(crate) mod a;\n";
        assert_eq!(compound_test_modules("src/lib.rs", text), ["src/a.rs"]);
        let after_other = "#[cfg(all(test, x))]\nfn f() {}\nmod b;\n";
        assert_eq!(
            compound_test_modules("src/lib.rs", after_other),
            Vec::<String>::new()
        );
        let any = "#[cfg(any(test, feature = \"harness\"))]\nmod harness;\n";
        assert_eq!(
            compound_test_modules("src/lib.rs", any),
            Vec::<String>::new()
        );
    }

    #[test]
    fn exclude_globs_reads_the_list_without_its_comments() {
        let toml = "exclude_re = [\"x\"]\n# a note\nexclude_globs = [\n    \"a/b.rs\", # why\n    \"c/**\",\n]\ntimeout_multiplier = 3.0\n";
        assert_eq!(exclude_globs(toml), ["a/b.rs", "c/**"]);
        assert_eq!(exclude_globs("timeout = 1\n"), Vec::<String>::new());
    }

    #[test]
    fn a_module_no_glob_covers_is_reported() {
        let modules = vec![
            "a/b.rs".to_owned(),
            "c/d/e.rs".to_owned(),
            "cd/e.rs".to_owned(),
        ];
        let globs = vec!["a/b.rs".to_owned(), "c/**".to_owned()];
        assert_eq!(not_excluded(&modules, &globs), ["cd/e.rs"]);
    }
}
