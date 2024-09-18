// following fields are required
// Architectures
// Components

use core::arch;

use super::types::{MD5Sum, Sha256Sum};
use chrono::{DateTime, Utc};
use hex::FromHex;
use nom::{
    branch::alt,
    bytes::complete::{tag, tag_no_case, take_until1, take_while1},
    character::complete::{
        self, alphanumeric1, anychar, hex_digit1, line_ending, not_line_ending, space0, space1,
    },
    combinator::{map, map_res, opt, recognize},
    error::ParseError,
    multi::{many0, many1, separated_list1},
    sequence::{delimited, pair, preceded, separated_pair, terminated, tuple},
    IResult, InputTakeAtPosition, Parser,
};
use thiserror::Error;

#[derive(Debug, PartialEq, Eq)]
pub enum ReleaseAttribute<'a> {
    Suite(&'a str),
    Codename(&'a str),
    Architectures(Vec<&'a str>),
    Components(Vec<&'a str>),
    Sha256(Vec<(Sha256Sum, u64, &'a str)>),
    MD5(Vec<(MD5Sum, u64, &'a str)>),
    Generic(&'a str, &'a str),
}

pub struct Attributes<'a> {
    pub suite: Option<&'a str>,
    pub architectures: &'a [&'a str],
    pub components: &'a [&'a str],
    pub sha256: &'a [(Sha256Sum, u64, &'a str)],
}

#[derive(Error, Debug)]
pub enum Error {
    #[error("invalid sha256 sum")]
    InvalidSha256 {
        #[from]
        source: hex::FromHexError,
    },
    #[error("parse error")]
    ReleaseParseError {
        #[from]
        source: nom::Err<nom::error::Error<&'static str>>,
    },
    #[error("missing attributes {0:?}")]
    MissingAttribute(&'static str),
}

fn non_space(input: &str) -> IResult<&str, &str> {
    input.split_at_position_complete(char::is_whitespace)
}

fn space_separated_list(input: &str) -> IResult<&str, Vec<&str>> {
    separated_list1(space1, non_space)(input)
}

fn single_line_value(input: &str) -> IResult<&str, &str> {
    terminated(not_line_ending, opt(line_ending))(input)
}

fn multi_line_value<'a, F, O, E: ParseError<&'a str>>(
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

fn key<'a: 'b, 'b>(k: &'a str) -> impl Fn(&'b str) -> IResult<&'b str, &'b str> {
    move |input| terminated(tag_no_case(k), pair(tag(":"), space0))(input)
}

fn suite(input: &str) -> IResult<&str, ReleaseAttribute> {
    map(
        preceded(key("Suite"), single_line_value),
        ReleaseAttribute::Suite,
    )(input)
}

fn architectures(input: &str) -> IResult<&str, ReleaseAttribute> {
    map(
        preceded(
            key("Architectures"),
            single_line_value.and_then(space_separated_list),
        ),
        ReleaseAttribute::Architectures,
    )(input)
}

fn components(input: &str) -> IResult<&str, ReleaseAttribute> {
    map(
        preceded(
            key("Components"),
            single_line_value.and_then(space_separated_list),
        ),
        ReleaseAttribute::Components,
    )(input)
}

fn generic(input: &str) -> IResult<&str, ReleaseAttribute> {
    map(
        separated_pair(take_until1(":"), tag(":"), single_line_value),
        |(k, v)| ReleaseAttribute::Generic(k, v),
    )(input)
}

fn sha256sum(input: &str) -> IResult<&str, Sha256Sum> {
    Sha256Sum::from_hex(input)
}

fn sha256_record(input: &str) -> IResult<&str, (Sha256Sum, u64, &str)> {
    map(
        tuple((sha256sum, space1, complete::u64, space1, not_line_ending)),
        |(hash, _, size, _, path)| (hash, size, path),
    )(input)
}

fn sha256(input: &str) -> IResult<&str, ReleaseAttribute> {
    map(
        preceded(key("SHA256"), multi_line_value(sha256_record)),
        ReleaseAttribute::Sha256,
    )(input)
}

fn md5sum(input: &str) -> IResult<&str, MD5Sum> {
    map_res(hex_digit1, |s: &str| FromHex::from_hex(s).map(MD5Sum))(input)
}

fn md5_record(input: &str) -> IResult<&str, (MD5Sum, u64, &str)> {
    map(
        tuple((md5sum, space1, complete::u64, space1, not_line_ending)),
        |(hash, _, size, _, path)| (hash, size, path),
    )(input)
}

fn md5(input: &str) -> IResult<&str, ReleaseAttribute> {
    map(preceded(key("MD5Sum"), multi_line_value(md5_record)), |r| {
        ReleaseAttribute::MD5(r)
    })(input)
}

fn attributes(input: &str) -> IResult<&str, Vec<ReleaseAttribute>> {
    many1(alt((
        suite,
        architectures,
        components,
        sha256,
        md5,
        generic,
    )))(input)
}

fn validate_attributes<'a: 'b, 'b>(
    attributes: &'b [ReleaseAttribute<'a>],
) -> Result<Attributes<'b>, Error> {
    let mut suite = None;
    let mut architectures = None;
    let mut components = None;
    let mut sha256 = None;
    for attr in attributes {
        match attr {
            ReleaseAttribute::Suite(s) => {
                suite = Some(*s);
            }
            ReleaseAttribute::Architectures(a) => {
                architectures = Some(a);
            }
            ReleaseAttribute::Components(c) => {
                components = Some(c);
            }
            ReleaseAttribute::Sha256(s) => {
                sha256 = Some(s);
            }
            _ => {}
        }
    }

    Ok(Attributes {
        suite,
        architectures: architectures.ok_or(Error::MissingAttribute("Architectures"))?,
        components: components.ok_or(Error::MissingAttribute("Components"))?,
        sha256: sha256.ok_or(Error::MissingAttribute("SHA256"))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_suite() {
        let input = "Suite: stable\n";
        let result = super::suite(input);
        assert_eq!(result, Ok(("", ReleaseAttribute::Suite("stable"))));
    }

    #[test]
    fn test_architectures() {
        let input =
            "Architectures: all amd64 arm64 armel armhf i386 mips64el mipsel ppc64el s390x\n";
        let result = super::architectures(input);
        assert_eq!(
            result,
            Ok((
                "",
                ReleaseAttribute::Architectures(vec![
                    "all", "amd64", "arm64", "armel", "armhf", "i386", "mips64el", "mipsel",
                    "ppc64el", "s390x"
                ])
            ))
        );
    }

    #[test]
    fn test_release() {
        let input = include_str!("../../resources/tests/Release");
        let result = attributes(input);
        assert!(result.is_ok(), "{:?}", result);
        let (_, attributes) = result.unwrap();
        assert_eq!(attributes.len(), 14, "{:?}", attributes);
        assert!(attributes.contains(&ReleaseAttribute::Suite("stable")));
        assert!(attributes.contains(&ReleaseAttribute::Architectures(vec![
            "all", "amd64", "arm64", "armel", "armhf", "i386", "mips64el", "mipsel", "ppc64el",
            "s390x"
        ])));
        assert!(attributes.contains(&ReleaseAttribute::Components(vec![
            "main",
            "contrib",
            "non-free-firmware",
            "non-free"
        ])));

        let md5s = attributes
            .iter()
            .filter_map(|attr| match attr {
                ReleaseAttribute::MD5(m) => Some(m),
                _ => None,
            })
            .next()
            .unwrap();
        assert_eq!(md5s.len(), 772);

        let sha256s = attributes
            .iter()
            .filter_map(|attr| match attr {
                ReleaseAttribute::Sha256(m) => Some(m),
                _ => None,
            })
            .next()
            .unwrap();
        assert_eq!(sha256s.len(), 772);
    }
}
