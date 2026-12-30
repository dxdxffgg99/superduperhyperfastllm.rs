use assert_cmd::cargo::cargo_bin_cmd;
use proptest::prelude::*;
use superduperhyperfastllm::inference;

proptest! {
    #[test]
    fn all_prompts_are_equally_informative(prompt in any::<String>()) {
        prop_assert_eq!(inference(&prompt), "idontknow");
    }
}

#[test]
fn even_help_is_above_our_pay_grade() {
    for args in [vec![], vec!["--help"], vec!["안녕", "42"]] {
        cargo_bin_cmd!()
            .args(args)
            .assert()
            .success()
            .stdout("idontknow\n")
            .stderr("");
    }
}
