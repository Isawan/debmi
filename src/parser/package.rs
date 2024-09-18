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

// example
//
// Package: acl2-source
// Source: acl2
// Version: 8.5dfsg-5
// Installed-Size: 18837
// Maintainer: Camm Maguire <camm@debian.org>
// Architecture: all
// Replaces: acl2 (<= 2.7-9)
// Depends: tex-common (>= 6.13)
// Breaks: acl2 (<= 2.7-9)
// Description: Computational Logic for Applicative Common Lisp: source files
// Homepage: https://www.cs.utexas.edu/users/moore/acl2/
// Description-md5: 24b72fcd3b9c9afee8776f2d281499a4
// Tag: devel::interpreter, devel::lang:lisp, field::mathematics,
//  implemented-in::lisp, interface::text-mode, role::program,
//  role::source, uitoolkit::ncurses
// Section: math
// Priority: optional
// Filename: pool/main/a/acl2/acl2-source_8.5dfsg-5_all.deb
// Size: 3587888
// MD5sum: 3a0792333f15c8b23553932ed94a46ac
// SHA256: 24f99d5111249821c83bdfecdfbb45a2631b7dcafa9636eca78fb6ffa3e99006
//
