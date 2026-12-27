#![allow(clippy::result_large_err)]

use can_dbc_pest::{DbcParser, Parser as _, Rule};
use pest::error::Error;
use pest::iterators::Pairs;

fn parse(input: &str, rule: Rule) -> Result<Pairs<'_, Rule>, Error<Rule>> {
    DbcParser::parse(rule, input)
}

#[test]
fn signal_prefixed_with_extra_lines() -> Result<(), Error<Rule>> {
    parse(
        "\n SG_ BasL2 : 3|2@0- (1,0) [0|0] \"x\" DFA_FUS",
        Rule::signal,
    )?;
    parse(
        "\n\n SG_ BasL2 : 3|2@0- (1,0) [0|0] \"x\" DFA_FUS",
        Rule::signal,
    )?;
    parse(
        "\n//comment \n SG_ BasL2 : 3|2@0- (1,0) [0|0] \"x\" DFA_FUS",
        Rule::signal,
    )?;
    parse(
        "\n  \n  //comment \n  \n SG_ BasL2 : 3|2@0- (1,0) [0|0] \"x\" DFA_FUS",
        Rule::signal,
    )?;
    parse(
        "\n  SG_ BasL2 : 3|2@0- (1,0) [0|0] \"x\" DFA_FUS\n\n  //comment\n  \n ",
        Rule::signal,
    )?;

    Ok(())
}

#[test]
fn environment_variable_with_fractional_values() {
    let pairs = parse(
        r#"EV_ Voltage: 1 [-0.5|1.5E1] "V" 0.25 3 DUMMY_NODE_VECTOR0 Node0;"#,
        Rule::environment_variable,
    )
    .unwrap();
    let find = |rule| pairs.clone().flatten().find(|v| v.as_rule() == rule);
    assert_eq!(find(Rule::init_value).unwrap().as_str(), "0.25");
    assert_eq!(find(Rule::ev_id).unwrap().as_str(), "3");
}
