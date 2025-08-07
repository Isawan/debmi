use nom::{
    bytes::complete::{tag, take_until},
    character::complete::line_ending,
    sequence::{delimited, preceded},
    IResult,
};

use super::types::{MD5Sum, Sha1Sum, Sha256Sum};

struct PackageAttributes {
    pub filename: String,
    pub size: u64,
    pub md5sum: MD5Sum,
    pub sha1: Sha1Sum,
    pub sha256: Sha256Sum,
}

fn filename(input: &str) -> IResult<&str, &str> {
    delimited(tag("Filename: "), take_until("\n"), line_ending)(input)
}

fn size(input: &str) -> IResult<&str, u64> {
    delimited(tag("Size: "), nom::character::complete::u64, line_ending)(input)
}

fn md5sum(input: &str) -> IResult<&str, MD5Sum> {
    delimited(tag("MD5sum: "), MD5Sum::from_hex, line_ending)(input)
}

fn sha1(input: &str) -> IResult<&str, Sha1Sum> {
    delimited(tag("SHA1: "), Sha1Sum::from_hex, line_ending)(input)
}

fn sha256(input: &str) -> IResult<&str, Sha256Sum> {
    delimited(tag("SHA256: "), Sha256Sum::from_hex, line_ending)(input)
}
