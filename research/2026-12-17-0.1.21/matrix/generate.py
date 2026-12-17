import re
import sys

from matrix import Catalogue


class Generator:
    HELPER = r'''
struct Tangle {
    name: &'static str,
    files: &'static [(&'static str, &'static str)],
    changes: &'static [(&'static str, &'static str)],
    settings: &'static [(&'static str, &'static str)],
    ways: &'static [(&'static str, Option<&'static str>)],
    apple: &'static [&'static str],
}

impl Tangle {
    const PLACE: &'static str = "ABSOLUTE";

    fn laid(&self, way: &str) -> Project {
        let project = Project::lay(&format!("tangle-{}-{way}", self.name), &[]);
        for (path, content) in self.files {
            self.put(&project, path, content);
        }
        project
    }

    fn put(&self, project: &Project, path: &str, content: &str) {
        let site = project.site.display().to_string();
        Live::put(
            &project.site.join(path),
            content.replace(Self::PLACE, &site).as_bytes(),
        );
    }

    fn native(&self, twin: &Project) -> Result<String, String> {
        let target = twin.directory.join("native").display().to_string();
        let output = twin.cargo_with(
            &["run", "--offline", "-q", "--target-dir", &target],
            self.settings,
        );
        match output.status.success() {
            true => Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned()),
            false => Err(String::from_utf8_lossy(&output.stderr).into_owned()),
        }
    }

    fn agrees(&self, native: &Result<String, String>, step: usize, reply: &Reply, label: &str) {
        let expected = match (Foreign::apple(), self.apple.get(step)) {
            (true, Some(value)) => Ok(String::from(*value)),
            _ => native.clone(),
        };
        match expected {
            Ok(value) => assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, value.as_str()),
                "{label}"
            ),
            Err(said) => {
                let kind = match said.contains("panicked at") {
                    true => "runtime",
                    false => "diagnostic",
                };
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (500, kind),
                    "{label}\n{}\nnatively:\n{said}",
                    reply.body
                );
                let first = said
                    .lines()
                    .find(|line| line.starts_with("error") && !line.contains('/'));
                if let Some(first) = first {
                    assert!(
                        reply.body.contains(first),
                        "{label}: {first} is not in the answer\n{}",
                        reply.body
                    );
                }
            }
        }
    }

    fn answers(
        &self,
        native: &Result<String, String>,
        step: usize,
        refusal: Option<&str>,
        live: &Live,
        label: &str,
    ) {
        let reply = live.get("/");
        let label = format!("{} {label}\n{}", self.name, live.told());
        match refusal {
            Some(reason) => {
                assert!(native.is_ok(), "{label}: natively {native:?}");
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (501, "unsupported"),
                    "{label}\n{}",
                    reply.body
                );
                assert!(reply.body.contains(reason), "{label}\n{}", reply.body);
            }
            None => self.agrees(native, step, &reply, &label),
        }
    }

    fn locked(&self, twin: &Project, project: &Project, refusal: Option<&str>, label: &str) {
        let native = fs::read(twin.site.join("Cargo.lock")).ok();
        let served = fs::read(project.site.join("Cargo.lock")).ok();
        if refusal.is_none() {
            assert!(
                native == served,
                "{} {label}: the lockfile of the served folder is not the one cargo run wrote\nnatively:\n{}\nserved:\n{}",
                self.name,
                String::from_utf8_lossy(&native.unwrap_or_default()),
                String::from_utf8_lossy(&served.unwrap_or_default())
            );
        }
    }

    fn held(&self) {
        let twin = self.laid("native");
        let before = self.native(&twin);
        let mut served = Vec::new();
        for (way, refusal) in self.ways {
            let project = self.laid(way);
            let options: &[&str] = match *way {
                "interface" => &["--api"],
                _ => &[],
            };
            let mut settings = self.settings.to_vec();
            settings.extend(Project::TOKEN);
            let mut first = project.serve(options, &settings);
            self.answers(&before, 0, *refusal, &first, &format!("{way}, the first start"));
            self.answers(&before, 0, *refusal, &first, &format!("{way}, the second request"));
            self.locked(&twin, &project, *refusal, &format!("{way}, after the first start"));
            first.stop();
            let second = project.serve(options, &settings);
            self.answers(&before, 0, *refusal, &second, &format!("{way}, the second start"));
            served.push((way, refusal, project, second, first));
        }
        for (step, (path, content)) in self.changes.iter().enumerate() {
            self.put(&twin, path, content);
            let after = self.native(&twin);
            for (way, refusal, project, live, _) in &served {
                self.put(project, path, content);
                self.answers(&after, step + 1, **refusal, live, &format!("{way}, after change {}", step + 1));
            }
        }
        for (way, refusal, project, live, _) in &served {
            let _ = live;
            self.locked(&twin, project, **refusal, &format!("{way}, at the end"));
        }
    }
}
'''

    REFUSALS = {
        15: {"plain": "is named by an absolute path in one manifest and by a relative path in another", "interface": "is named by an absolute path, and while the interface for programs is on"},
        23: {"plain": "c 0.1.0 has a build script", "interface": "a local library has a build script"},
    }
    APPLE = {36: ["mac 1", "mac 1", "mac 10", "mac 10"]}
    NAMES = {
        1: "a_static_of_a_library_two_others_share_is_one",
        2: "a_chain_of_three_libraries_follows_its_leaf",
        3: "a_library_renamed_with_package",
        4: "one_library_under_two_names_fails_as_cargo_fails",
        5: "two_versions_of_one_local_library",
        6: "the_features_of_a_shared_library_are_united",
        7: "an_optional_library_behind_a_feature",
        8: "the_default_features_of_a_library_switched_off_and_on",
        9: "a_crate_from_the_registry_with_a_crate_of_its_own",
        10: "a_type_of_a_crate_crosses_a_library_a_crate_and_the_page",
        11: "two_versions_of_one_crate_from_the_registry",
        12: "a_library_named_for_another_target_is_not_built_and_not_missed",
        13: "a_library_with_a_dev_and_a_build_dependency_of_its_own",
        14: "a_cycle_through_a_dev_dependency",
        15: "one_library_by_a_relative_and_by_an_absolute_path_is_refused_with_the_reason",
        16: "the_lints_of_the_page_do_not_reach_a_library",
        17: "the_lints_of_an_inner_library_fail_it_until_it_is_repaired",
        18: "a_cfg_from_rustflags_reaches_the_page_a_library_and_a_crate",
        19: "a_cfg_from_a_configuration_reaches_the_page_a_library_and_a_crate",
        20: "a_denied_lint_from_a_configuration_is_capped_for_a_crate_and_holds_for_a_library",
        21: "a_profile_for_one_package_of_the_chain",
        22: "a_profile_for_every_package_but_the_page",
        23: "a_build_script_in_the_leaf_of_a_chain_is_refused_and_named",
        24: "destructors_of_two_libraries_write_to_a_static_of_a_third",
        25: "a_trait_of_a_third_library_generic_dyn_and_by_its_type",
        26: "a_library_whose_crate_name_and_source_differ_from_its_package",
        27: "a_library_inside_the_folder_of_another",
        28: "the_layout_of_a_type_of_the_leaf_changes_and_changes_back",
        29: "one_name_for_two_libraries_in_two_crates",
        30: "modules_of_the_same_name_in_two_libraries",
        31: "a_library_begins_to_use_another_and_stops_and_the_lockfile_follows",
        32: "a_const_behind_a_generic_function_of_the_leaf",
        33: "a_feature_of_a_crate_switched_on_by_a_library_and_another_version_for_the_page",
        34: "the_version_and_the_edition_of_the_leaf_change",
        35: "an_optional_library_whose_feature_is_off_and_then_on",
        36: "a_library_for_macos_with_a_library_of_its_own_and_one_for_linux",
        37: "a_crate_from_the_registry_comes_into_a_library_and_goes_and_the_lockfile_follows",
    }

    @staticmethod
    def literal(text):
        text = text.replace("probe-inner", "rusterpret-test-inner").replace("probe_inner", "rusterpret_test_inner")
        text = text.replace("probe-outer", "rusterpret-test-outer").replace("probe_outer", "rusterpret_test_outer")
        escaped = text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
        return f'"{escaped}"'

    def tests(self):
        out = []
        for number, case in enumerate(Catalogue.cases("ABSOLUTE"), 1):
            name = self.NAMES[number]
            files = "".join(f"            ({self.literal(path)}, {self.literal(content)}),\n" for path, content in case.files.items())
            changes = "".join(f"            ({self.literal(path)}, {self.literal(content)}),\n" for path, content in case.changes)
            settings = "".join(f"({self.literal(key)}, {self.literal(value)}), " for key, value in case.environment.items()).rstrip(", ")
            refusals = self.REFUSALS.get(number, {})
            ways = ", ".join(f'("{way}", {"Some(" + self.literal(refusals[way]) + ")" if way in refusals else "None"})' for way in case.ways)
            apple = ", ".join(self.literal(value) for value in self.APPLE.get(number, []))
            out.append(f'''
#[test]
fn tangle_{name}() {{
    Tangle {{
        name: "{number:02}",
        files: &[
{files}        ],
        changes: &[
{changes}        ],
        settings: &[{settings}],
        ways: &[{ways}],
        apple: &[{apple}],
    }}
    .held();
}}
''')
        return "".join(out)


if __name__ == "__main__":
    generator = Generator()
    open(sys.argv[1], "w").write(Generator.HELPER + generator.tests())
