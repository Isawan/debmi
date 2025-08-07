use nom::{
    branch::alt,
    bytes::complete::{tag, tag_no_case, take_until},
    character::complete::{
        alphanumeric1, line_ending, multispace1, newline, not_line_ending, space1,
    },
    combinator::{opt, value},
    error::ParseError,
    multi::{many1, separated_list1},
    sequence::{delimited, pair, preceded, terminated, tuple},
    IResult, InputTakeAtPosition, Parser,
};

pub(crate) fn attribute<'a: 'b, 'b, O, T: Parser<&'b str, O, nom::error::Error<&'b str>>>(
    name: &'a str,
    t: T,
) -> impl FnMut(&'b str) -> IResult<&'b str, O> {
    delimited(
        tuple((tag_no_case(name), tag(":"), multispace1)),
        t,
        opt(newline),
    )
}

pub(crate) fn multi_line_value<'a, F, O, E: ParseError<&'a str>>(
    item_parser: F,
) -> impl Fn(&'a str) -> IResult<&'a str, Vec<O>, E>
where
    F: Fn(&'a str) -> IResult<&'a str, O, E> + Copy + 'a,
{
    move |input| {
        delimited(
            pair(line_ending, space1),
            separated_list1(pair(line_ending, space1), item_parser),
            opt(line_ending),
        )(input)
    }
}

pub(crate) fn simple_value(input: &str) -> IResult<&str, &str> {
    terminated(not_line_ending, opt(line_ending))(input)
}

fn non_space(input: &str) -> IResult<&str, &str> {
    input.split_at_position_complete(char::is_whitespace)
}

fn v<G, I, O, E>(parser: G) -> impl Parser<I, (), E>
where
    G: Parser<I, O, E>,
    E: ParseError<I>,
{
    value((), parser)
}

pub(crate) fn list(input: &str) -> IResult<&str, Vec<&str>> {
    separated_list1(alt((v(space1), v(tuple((newline, space1))))), non_space)(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_non_whitespace() {
        assert_eq!(non_space(" "), Ok((" ", "")));
    }

    #[test]
    fn test_newline_is_whitespace() {
        assert_eq!(non_space("\n\n"), Ok(("\n\n","")));
    }
}
