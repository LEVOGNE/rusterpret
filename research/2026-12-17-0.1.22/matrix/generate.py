import sys

from workspace import Catalogue


class Generator:
    NAMES = {
        1: "a_member_the_page_uses", 2: "an_empty_workspace_table_with_a_path_dependency", 3: "members_by_a_glob",
        4: "a_glob_with_an_excluded_folder_whose_manifest_is_broken", 6: "default_members_with_the_package_at_the_root",
        7: "the_version_and_edition_a_workspace_gives_a_member", 8: "a_dependency_of_the_workspace_with_a_path",
        9: "a_dependency_of_the_workspace_with_features_taken_as_optional", 10: "a_dependency_of_the_workspace_for_tests_and_build_scripts",
        11: "the_lints_of_the_workspace_taken_by_a_member", 12: "metadata_of_the_workspace", 13: "a_profile_at_the_root_holds_for_a_member",
        14: "a_profile_in_a_member_is_not_looked_at", 15: "a_feature_a_member_nobody_uses_asks_for_with_the_resolver_1",
        17: "a_feature_a_member_nobody_uses_asks_for_with_the_resolver_3", 20: "a_member_nobody_uses_that_stops_compiling",
        21: "a_member_nobody_uses_arrives_and_goes", 24: "members_change_version_and_features",
        25: "members_with_crates_of_the_registry_one_used_by_nobody", 26: "flags_of_the_environment_reach_a_member",
        27: "env_of_the_configuration_reaches_a_member", 28: "the_lints_of_the_page_do_not_reach_a_member",
        35: "a_member_nobody_uses_with_a_manifest_that_is_too_large", 36: "a_glob_that_meets_a_folder_without_a_manifest_fails_as_cargo_fails",
        37: "two_members_with_one_package_name_fail_as_cargo_fails", 41: "a_circle_over_the_page_fails_as_cargo_fails",
        43: "a_folder_below_a_glob_gets_its_manifest_later", 46: "patterns_with_a_set_and_a_question_mark",
        47: "the_page_takes_the_lints_of_the_workspace_and_the_profile_of_the_root", 49: "the_profile_of_one_member_and_the_lints_of_another",
    }

    @staticmethod
    def literal(text):
        text = text.replace("probe-inner", "rusterpret-test-inner").replace("probe_inner", "rusterpret_test_inner")
        text = text.replace("probe-outer", "rusterpret-test-outer").replace("probe_outer", "rusterpret_test_outer")
        escaped = text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
        return f'"{escaped}"'

    def tests(self):
        out = []
        for number, case in enumerate(Catalogue.cases(), 1):
            if number not in self.NAMES:
                continue
            assert not case.prepare and not case.site and not case.api and all(isinstance(path, str) for path, _ in case.changes), number
            files = "".join(f"            ({self.literal(path)}, {self.literal(content)}),\n" for path, content in case.files.items())
            changes = "".join(f"            ({self.literal(path)}, {self.literal(content)}),\n" for path, content in case.changes)
            settings = "".join(f"({self.literal(key)}, {self.literal(value)}), " for key, value in case.environment.items()).rstrip(", ")
            ways = ", ".join(f'("{way}", None)' for way in case.ways if number != 37 or way == "plain")
            out.append(f'''
#[test]
fn workspace_{self.NAMES[number]}() {{
    Tangle {{
        name: "w{number:02}",
        files: &[
{files}        ],
        changes: &[
{changes}        ],
        settings: &[{settings}],
        ways: &[{ways}],
        apple: &[],
    }}
    .held();
}}
''')
        return "".join(out)


if __name__ == "__main__":
    open(sys.argv[1], "a").write(Generator().tests())
