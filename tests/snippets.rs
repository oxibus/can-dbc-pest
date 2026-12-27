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

#[test]
fn relation_attribute_values() {
    let rules = |input| {
        let pair = parse(input, Rule::ba_rel).unwrap().next().unwrap();
        let data = pair.into_inner().next_back().unwrap().into_inner();
        data.map(|v| v.as_rule()).collect::<Vec<_>>()
    };
    assert_eq!(
        rules(r#"BA_REL_ "Attr" BU_EV_REL_ Node0 Voltage "text";"#),
        [Rule::ident, Rule::env_var_name, Rule::quoted_str]
    );
    // Names that start with a keyword are not cut
    assert_eq!(
        rules(r#"BA_REL_ "Attr" BU_EV_REL_ Node0 SG_1 5;"#),
        [Rule::ident, Rule::env_var_name, Rule::number]
    );
    assert_eq!(
        rules(r#"BA_REL_ "Attr" BU_BO_REL_ Node0 100 5;"#),
        [Rule::ident, Rule::message_id, Rule::number]
    );
    assert_eq!(
        rules(r#"BA_REL_ "Attr" BU_SG_REL_ Node0 SG_ 100 Signal 5;"#),
        [Rule::ident, Rule::signal_var]
    );
}
