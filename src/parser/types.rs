use hex::{decode, decode_to_slice};
use nom::{bytes::complete::take, error::ErrorKind, IResult};

trait NewFromBytes {
    fn from(bytes: [u8; 32]) -> Self;
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) struct MD5Sum(pub(crate) [u8; 16]);

impl MD5Sum {
    pub(crate) fn from_hex(input: &str) -> IResult<&str, Self> {
        // ensure length error is handled
        let (input, possible_hex_string) = take(32usize)(input)?;
        let mut md5 = [0; 16];
        // shouldn't panic as we have 32 hex digits
        decode_to_slice(possible_hex_string, &mut md5).map_err(|e| {
            nom::Err::Error(nom::error::Error::new(
                possible_hex_string,
                ErrorKind::HexDigit,
            ))
        })?;
        Ok((input, MD5Sum(md5)))
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) struct Sha256Sum(pub(crate) [u8; 32]);

impl Sha256Sum {
    pub(crate) fn from_hex(input: &str) -> IResult<&str, Self> {
        let (input, possible_hex_string) = take(64usize)(input)?;
        let mut sha256 = [0; 32];
        decode_to_slice(possible_hex_string, &mut sha256).map_err(|e| {
            nom::Err::Error(nom::error::Error::new(
                possible_hex_string,
                ErrorKind::HexDigit,
            ))
        })?;
        Ok((input, Sha256Sum(sha256)))
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) struct Sha1Sum(pub(crate) [u8; 20]);

impl Sha1Sum {
    pub(crate) fn from_hex(input: &str) -> IResult<&str, Self> {
        let (input, possible_hex_string) = take(40usize)(input)?;
        let mut sha1 = [0; 20];
        decode_to_slice(possible_hex_string, &mut sha1).map_err(|e| {
            nom::Err::Error(nom::error::Error::new(
                possible_hex_string,
                ErrorKind::HexDigit,
            ))
        })?;
        Ok((input, Sha1Sum(sha1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_md5sum() {
        let input = "0123456789abcdef0123456789abcdef";
        let expected = MD5Sum([
            0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab,
            0xcd, 0xef,
        ]);
        let (input, result) = MD5Sum::from_hex(input).unwrap();
        assert_eq!(input, "");
        assert_eq!(result, expected);
    }

    #[test]
    fn test_md5sum_short_input() {
        let input = "0123456789abcdef";
        let result = MD5Sum::from_hex(input);
        assert!(result.is_err());
    }

    #[test]
    fn test_md5sum_long_input() {
        let input = "0123456789abcdef0123456789abcdef0123456789abcdef";
        let (remaining, value) = MD5Sum::from_hex(input).unwrap();
        assert_eq!(remaining, "0123456789abcdef");
        assert_eq!(
            value,
            MD5Sum([
                0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab,
                0xcd, 0xef,
            ])
        );
    }

    #[test]
    fn test_md5sum_invalid_character() {
        let input = "0123456789abcdef0123456789abcden";
        let result = MD5Sum::from_hex(input);
        assert!(result.is_err());
    }

    #[test]
    fn test_sha256sum() {
        let input = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let expected = Sha256Sum([
            0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab,
            0xcd, 0xef, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0x01, 0x23, 0x45, 0x67,
            0x89, 0xab, 0xcd, 0xef,
        ]);
        let (input, result) = Sha256Sum::from_hex(input).unwrap();
        assert_eq!(input, "");
        assert_eq!(result, expected);
    }

    #[test]
    fn test_sha256sum_short_input() {
        let input = "0123456789abcdef0123456789abcdef0123456789abcdef";
        let result = Sha256Sum::from_hex(input);
        assert!(result.is_err());
    }


}
