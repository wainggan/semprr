#![doc = include_str!("../readme.md")]

#![no_std]

#[cfg(feature = "std")]
extern crate std;


/// representation of a [semantic version](https://semver.org/).
#[derive(Clone)]
pub struct SemVer<'a> {
	major: u64,
	minor: u64,
	patch: u64,
	pre: nyarray::switch::SwitchVec<COUNT, Field<'a>>,
	meta: nyarray::switch::SwitchVec<COUNT, Field<'a>>,
}

const COUNT: usize = 8;

/// representation of prerelease versions or build metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Field<'a> {
	/// represents a number.
	Number(u64),
	/// represents a string.
	/// this should always be valid ascii, of characters `[A-Za-z-]`.
	Identifier(&'a str),
}

impl<'a> SemVer<'a> {
	/// creates a new `SemVer`.
	/// 
	/// currently, if `no_std`, this implementation can support at most 8 fields.
	/// 
	/// ## examples
	/// 
	/// ```
	/// # use semprr::*;
	/// // == "1.0.0-rc.4"
	/// let semver = SemVer::new(
	///     1, 0, 0,
	///     [
	///         Field::Identifier("rc"),
	///         Field::Number(4),
	///     ],
	///     [],
	/// );
	/// ```
	pub fn new(
		major: u64,
		minor: u64,
		patch: u64,
		pre: impl IntoIterator<Item = Field<'a>>,
		meta: impl IntoIterator<Item = Field<'a>>,
	) -> Self {
		let pre = pre.into_iter().collect();
		let meta = meta.into_iter().collect();

		Self {
			major,
			minor,
			patch,
			pre,
			meta,
		}
	}

	/// returns the major version.
	/// 
	/// ## examples
	/// 
	/// ```
	/// # fn main() -> Result<(), Box<dyn core::error::Error>> {
	/// # use semprr::SemVer;
	/// let semver = SemVer::decode("1.2.3")?;
	/// assert_eq!(semver.major(), 1);
	/// # Ok(())
	/// # }
	/// ```
	#[inline]
	pub fn major(&self) -> u64 {
		self.major
	}

	#[inline]
	pub fn major_bump(&mut self) {
		self.major += 1;
		self.minor = 0;
		self.patch = 0;
		self.pre.clear();
	}

	/// returns the minor version.
	/// 
	/// ## examples
	/// 
	/// ```
	/// # fn main() -> Result<(), Box<dyn core::error::Error>> {
	/// # use semprr::*;
	/// let semver = SemVer::decode("1.2.3")?;
	/// assert_eq!(semver.minor(), 2);
	/// # Ok(())
	/// # }
	/// ```
	#[inline]
	pub fn minor(&self) -> u64 {
		self.minor
	}

	#[inline]
	pub fn minor_bump(&mut self) {
		self.minor += 1;
		self.patch = 0;
		self.pre.clear();
	}

	/// returns the patch version.
	/// 
	/// ## examples
	/// 
	/// ```
	/// # fn main() -> Result<(), Box<dyn core::error::Error>> {
	/// # use semprr::*;
	/// let semver = SemVer::decode("1.2.3")?;
	/// assert_eq!(semver.patch(), 3);
	/// # Ok(())
	/// # }
	/// ```
	#[inline]
	pub fn patch(&self) -> u64 {
		self.patch
	}

	#[inline]
	pub fn patch_bump(&mut self) {
		self.patch += 1;
		self.pre.clear();
	}

	/// returns an iterator to prerelease fields.
	/// 
	/// ## examples
	/// 
	/// ```
	/// # fn main() -> Result<(), Box<dyn core::error::Error>> {
	/// # use semprr::*;
	/// let semver = SemVer::decode("1.0.0-a.b.4+c")?;
	/// 
	/// let mut iter = semver.prerelease();
	/// 
	/// assert_eq!(iter.next(), Some(Field::Identifier("a")));
	/// assert_eq!(iter.next(), Some(Field::Identifier("b")));
	/// assert_eq!(iter.next(), Some(Field::Number(4)));
	/// assert_eq!(iter.next(), None);
	/// # Ok(())
	/// # }
	/// ```
	#[inline]
	pub fn prerelease(&self) -> impl Iterator<Item = Field<'a>> {
		self.pre.iter().cloned()
	}

	#[inline]
	pub fn prerelease_push(&mut self, field: Field<'a>) -> Result<(), Field<'a>> {
		self.pre.push(field)
	}

	#[inline]
	pub fn prerelease_clear(&mut self) {
		self.pre.clear();
	}

	/// returns an iterator to metadata fields.
	/// 
	/// ## examples
	/// 
	/// ```
	/// # fn main() -> Result<(), Box<dyn core::error::Error>> {
	/// # use semprr::*;
	/// let semver = SemVer::decode("1.0.0-a+b.c.4")?;
	/// 
	/// let mut iter = semver.metadata();
	/// 
	/// assert_eq!(iter.next(), Some(Field::Identifier("b")));
	/// assert_eq!(iter.next(), Some(Field::Identifier("c")));
	/// assert_eq!(iter.next(), Some(Field::Number(4)));
	/// assert_eq!(iter.next(), None);
	/// # Ok(())
	/// # }
	/// ```
	#[inline]
	pub fn metadata(&self) -> impl Iterator<Item = Field<'a>> {
		self.meta.iter().cloned()
	}

	#[inline]
	pub fn metadata_push(&mut self, field: Field<'a>) -> Result<(), Field<'a>> {
		self.meta.push(field)
	}

	#[inline]
	pub fn metadata_clear(&mut self) {
		self.meta.clear();
	}

	/// decodes a semantic version encoded string.
	/// see [the reference](https://semver.org/) for their structure.
	/// 
	/// `src` is expected to follow the semantic versioning `2.0.0` syntax.
	/// invalid characters and syntax represent errors.
	/// 
	/// see also: [`SemVer::encode()`]
	/// 
	/// ## examples
	/// 
	/// basic usage:
	/// 
	/// ```
	/// # fn main() -> Result<(), Box<dyn core::error::Error>> {
	/// # use semprr::*;
	/// let semver: SemVer = SemVer::decode("1.0.0-rc.4+meta")?;
	/// 
	/// assert_eq!(semver.major(), 1);
	/// assert_eq!(semver.minor(), 0);
	/// assert_eq!(semver.patch(), 0);
	/// 
	/// let mut prerelease = semver.prerelease();
	/// assert_eq!(prerelease.next(), Some(Field::Identifier("rc")));
	/// assert_eq!(prerelease.next(), Some(Field::Number(4)));
	/// 
	/// let mut metadata = semver.metadata();
	/// assert_eq!(metadata.next(), Some(Field::Identifier("meta")));
	/// # Ok(())
	/// # }
	/// ```
	/// 
	/// only a limited subset of ascii characters are considered valid; those
	/// being `[A-Z]`, `[a-z]`, `[0-9]`, `'-'`, `'+'`, and `'.'`. invalid characters
	/// generate an error:
	/// 
	/// ```
	/// # use semprr::*;
	/// let invalid = SemVer::decode("1.1.1-/");
	/// assert!(matches!(invalid, Err(_)));
	/// ```
	/// 
	/// of course, invalid syntax also generates errors:
	///
	/// ```
	/// # use semprr::*;
	/// // there must be exactly 3 version numbers
	/// assert!(matches!(SemVer::decode("1.1.1.1"), Err(_)));
	/// // leading zeroes are invalid
	/// assert!(matches!(SemVer::decode("1.01.1"), Err(_)));
	/// // multiple metadata tags are invalid
	/// assert!(matches!(SemVer::decode("1.01.1+meta+meta"), Err(_)));
	/// // any whitespace is invalid
	/// assert!(matches!(SemVer::decode(" 1.01.1"), Err(_)));
	/// // etc
	/// ```
	pub fn decode(src: &'a str) -> Result<SemVer<'a>, Error> {
		let src_bytes = src.as_bytes();

		if !src_bytes.iter().all(util_is_valid) {
			return Err(Error::InvalidChar);
		}

		let version_bytes;
		let pre_bytes;
		let meta_bytes;

		{
			// https://semver.org/#spec-item-9
			// https://semver.org/#spec-item-10
			
			let mut split = src_bytes.splitn(2, |c| *c == b'+');

			let first = split.next().expect("unreachable");

			if let Some(second) = split.next() {
				// `second` has meta
				meta_bytes = Some(second);
			}
			else {
				meta_bytes = None;
			}

			// `first` has version and may have pre

			let mut split = first.splitn(2, |c| *c == b'-');

			version_bytes = split.next().expect("unreachable");
			pre_bytes = split.next();
		}

		let major;
		let minor;
		let patch;

		{
			// https://semver.org/#spec-item-2

			let mut split = version_bytes.splitn(3, |c| *c == b'.');

			let major_bytes = split.next().ok_or(Error::EmptyField)?;
			major = try_number(major_bytes)?;

			let minor_bytes = split.next().ok_or(Error::EmptyField)?;
			minor = try_number(minor_bytes)?;

			let patch_bytes = split.next().ok_or(Error::EmptyField)?;
			patch = try_number(patch_bytes)?;
		}

		let mut pre = nyarray::switch::SwitchVec::new();
		let mut meta = nyarray::switch::SwitchVec::new();

		#[inline]
		fn part<'a>(bytes: &'a [u8], fields: &mut nyarray::switch::SwitchVec<COUNT, Field<'a>>) -> Result<(), Error> {
			let split = bytes.split(|c| *c == b'.');

			for section in split {
				let test = try_number(section);
				
				let field = match test {
					Ok(x) => Field::Number(x),
					Err(_) => Field::Identifier(try_identifier(section)?),
				};

				if fields.push(field).is_err() {
					break;
				}
			}

			Ok(())
		}

		if let Some(pre_bytes) = pre_bytes {
			part(pre_bytes, &mut pre)?;
		}

		if let Some(pre_meta) = meta_bytes {
			part(pre_meta, &mut meta)?;
		}

		Ok(SemVer {
			major,
			minor,
			patch,
			pre,
			meta,
		})
	}

	/// encode a `2.0.0` semantic version into a string.
	/// 
	/// see also: [`SemVer::decode()`]
	/// 
	/// ## examples
	/// 
	/// basic usage:
	/// 
	/// ```
	/// # use semprr::*;
	/// # extern crate std;
	/// # use std::prelude::*;
	/// let semver = SemVer::new(1, 0, 0, [], []);
	/// 
	/// let mut string = String::new();
	/// semver.encode(&mut string);
	/// 
	/// assert_eq!(string, "1.0.0");
	/// ```
	/// 
	/// note that [`SemVer`] implements `Display`, so one may invoke
	/// that implementation instead:
	/// 
	/// ```
	/// # use semprr::*;
	/// # extern crate std;
	/// # use std::prelude::*;
	/// let semver = SemVer::new(1, 0, 0, [], []);
	/// 
	/// use std::fmt::Write;
	/// let mut string = String::new();
	/// write!(&mut string, "{}", semver);
	/// 
	/// assert_eq!(string, "1.0.0");
	/// ```
	/// 
	/// # notes
	/// 
	/// this method does not fail if given invalid input, say for example,
	/// 
	/// ```
	/// # use semprr::*;
	/// # extern crate std;
	/// # use std::prelude::*;
	/// let semver = SemVer::new(1, 0, 0, [Field::Identifier("/")], []); // '/' is an invalid character
	/// let mut string = String::new();
	/// semver.encode(&mut string); // no failure!
	/// ```
	/// 
	/// care must be taken to avoid inputing an invalid character, as decoding
	/// the output will surely fail.
	pub fn encode(&self, mut write: impl core::fmt::Write) -> core::fmt::Result {
		write!(write, "{}.{}.{}", self.major(), self.minor(), self.patch())?;

		let count = self.prerelease().count();

		if count != 0 {
			write!(write, "-")?;
			
			for (i, field) in self.prerelease().enumerate() {
				match field {
					Field::Identifier(x) => write!(write, "{}", x)?,
					Field::Number(x) => write!(write, "{}", x)?,
				}

				if i != count - 1 {
					write!(write, ".")?;
				}
			}
		}

		let count = self.metadata().count();

		if count != 0 {
			write!(write, "+")?;

			for (i, field) in self.metadata().enumerate() {
				match field {
					Field::Identifier(x) => write!(write, "{}", x)?,
					Field::Number(x) => write!(write, "{}", x)?,
				}

				if i != count - 1 {
					write!(write, ".")?;
				}
			}
		}

		Ok(())
	}
}

impl core::cmp::Ord for SemVer<'_> {
	fn cmp(&self, other: &Self) -> core::cmp::Ordering {
		// https://semver.org/#spec-item-11

		let cmp = self.major.cmp(&other.major);
		if cmp != core::cmp::Ordering::Equal {
			return cmp;
		}
		
		let cmp = self.minor.cmp(&other.minor);
		if cmp != core::cmp::Ordering::Equal {
			return cmp;
		}
		
		let cmp = self.patch.cmp(&other.patch);
		if cmp != core::cmp::Ordering::Equal {
			return cmp;
		}

		let self_len = self.pre.len();
		let other_len = other.pre.len();

		if (self_len == 0 && other_len != 0) || (self_len != 0 && other_len == 0) {
			return other_len.cmp(&self_len);
		}

		for (x, y) in self.pre.iter().zip(other.pre.iter()) {
			match (x, y) {
				(Field::Number(x), Field::Number(y)) => {
					let cmp = x.cmp(y);
					if cmp != core::cmp::Ordering::Equal {
						return cmp;
					}
				}

				(Field::Identifier(x), Field::Identifier(y)) => {
					let cmp = x.cmp(y);
					if cmp != core::cmp::Ordering::Equal {
						return cmp;
					}
				}

				(Field::Number(_), Field::Identifier(_)) => {
					return core::cmp::Ordering::Less;
				}

				(Field::Identifier(_), Field::Number(_)) => {
					return core::cmp::Ordering::Greater;
				}
			}
		}

		self_len.cmp(&other_len)
	}
}

impl core::cmp::PartialOrd for SemVer<'_> {
	fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

impl core::cmp::Eq for SemVer<'_> {}

impl core::cmp::PartialEq for SemVer<'_> {
	fn eq(&self, other: &Self) -> bool {
		self.cmp(other) == core::cmp::Ordering::Equal
	}
}

impl core::fmt::Display for SemVer<'_> {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		self.encode(f)
	}
}

impl core::fmt::Debug for SemVer<'_> {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		write!(f, "(SemVer \"{}\")", self)
	}
}

/// error type, generated from [`SemVer::decode()`].
#[derive(Debug, PartialEq)]
pub enum Error {
	/// the version contained an empty field (ex: `1..0`, `1.0.0-`).
	EmptyField,

	/// the version contained a leading zero (ex: `1.01.0`, `1.0.0-03`)
	/// 
	/// note a subtlety here: `1.0.0-03x` has a prerelease field that
	/// starts with a zero, but is nonetheless valid since it gets parsed
	/// as an identifier thanks to the `x` character.
	LeadingZero,

	/// the version contained an invalid character.
	/// 
	/// semantic versions must be entirely ascii and entirely consisting of
	/// only the following characters:
	/// `[A-Z]`, `[a-z]`, `[0-9]`, `'.'`, `'+'`, and `'-'`.
	/// 
	/// this error may also be generated if a character appeared in an
	/// invalid location (ex `1.0.0-0+0+0`).
	InvalidChar,
}

impl core::fmt::Display for Error {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			Error::EmptyField => write!(f, "contains an empty field"),
			Error::LeadingZero => write!(f, "contains leading zero"),
			Error::InvalidChar => write!(f, "contains invalid character"),
		}
	}
}

impl core::error::Error for Error {}


#[inline]
fn util_is_letter(c: &u8) -> bool {
	matches!(*c, b'A'..=b'Z' | b'a'..=b'z' | b'-')
}

#[inline]
fn util_is_number(c: &u8) -> bool {
	c.is_ascii_digit()
}

#[inline]
fn util_is_identifier(c: &u8) -> bool {
	util_is_number(c) || util_is_letter(c)
}

#[inline]
fn util_is_valid(c: &u8) -> bool {
	util_is_identifier(c) || matches!(*c, b'.' | b'+')
}


#[inline]
fn try_number(src: &[u8]) -> Result<u64, Error> {
	if src.is_empty() {
		return Err(Error::EmptyField);
	}

	let mut iter = src.iter();

	{
		let first = iter.next().ok_or(Error::EmptyField)?;
		if *first == b'0' {
			if src.len() == 1 {
				return Ok(0);
			}
			else {
				return Err(Error::LeadingZero);
			}
		}
	}

	let mut num = 0;
	
	for c in src {
		if !util_is_number(c) {
			return Err(Error::InvalidChar)
		}
		num *= 10;
		num += (c - b'0') as u64;
	}

	Ok(num)
}

#[inline]
fn try_identifier(src: &[u8]) -> Result<&str, Error> {
	enum State {
		Initial,
		Invalid,
		Identifier,
	}

	let mut state = State::Initial;

	for c in src {
		match state {
			State::Initial => {
				if *c == b'0' {
					state = State::Invalid;
				}
				else {
					state = State::Identifier;
				}
			}

			State::Invalid => {
				if util_is_letter(c) {
					state = State::Identifier;
				}
			}

			State::Identifier => (),
		}
	}

	match state {
		State::Initial => Err(Error::EmptyField),
		State::Invalid => Err(Error::LeadingZero),
		State::Identifier => Ok(str::from_utf8(src).unwrap())
	}
}


#[cfg(test)]
mod test {
	extern crate std;

    use crate::{Error, Field, SemVer};

	#[test]
	fn test_parse_ok() {
		assert_eq!(
			SemVer::decode("0.0.4"),
			Ok(SemVer::new(0, 0, 4, [], [])),
		);

		assert_eq!(
			SemVer::decode("1.2.3"),
			Ok(SemVer::new(1, 2, 3, [], [])),
		);

		assert_eq!(
			SemVer::decode("10.20.30"),
			Ok(SemVer::new(10, 20, 30, [], [])),
		);

		assert_eq!(
			SemVer::decode("1.1.2-prerelease+meta"),
			Ok(SemVer::new(1, 1, 2, [Field::Identifier("prerelease")], [Field::Identifier("meta")])),
		);

		assert_eq!(
			SemVer::decode("1.1.2+meta"),
			Ok(SemVer::new(1, 1, 2, [], [Field::Identifier("meta")])),
		);

		assert_eq!(
			SemVer::decode("1.1.2+meta-valid"),
			Ok(SemVer::new(1, 1, 2, [], [Field::Identifier("meta-valid")])),
		);

		assert_eq!(
			SemVer::decode("1.0.0-alpha"),
			Ok(SemVer::new(1, 0, 0, [Field::Identifier("alpha")], [])),
		);

		assert_eq!(
			SemVer::decode("1.0.0-alpha.beta"),
			Ok(SemVer::new(1, 0, 0, [Field::Identifier("alpha"), Field::Identifier("beta")], [])),
		);

		assert_eq!(
			SemVer::decode("1.0.0-alpha.beta.1"),
			Ok(SemVer::new(1, 0, 0, [Field::Identifier("alpha"), Field::Identifier("beta"), Field::Number(1)], [])),
		);

		assert_eq!(
			SemVer::decode("1.0.0-alpha0.valid"),
			Ok(SemVer::new(1, 0, 0, [Field::Identifier("alpha0"), Field::Identifier("valid")], [])),
		);

		assert_eq!(
			SemVer::decode("1.0.0-alpha.0valid"),
			Ok(SemVer::new(1, 0, 0, [Field::Identifier("alpha"), Field::Identifier("0valid")], [])),
		);

		assert_eq!(
			SemVer::decode("1.0.0-alpha-a.b-c-somethinglong+build.1-aef.1-its-okay"),
			Ok(SemVer::new(1, 0, 0, [Field::Identifier("alpha-a"), Field::Identifier("b-c-somethinglong")], [Field::Identifier("build"), Field::Identifier("1-aef"), Field::Identifier("1-its-okay")])),
		);

		assert_eq!(
			SemVer::decode("1.2.3-SNAPSHOT-123"),
			Ok(SemVer::new(1, 2, 3, [Field::Identifier("SNAPSHOT-123")], [])),
		);

		assert_eq!(
			SemVer::decode("1.2.3----RC-SNAPSHOT.12.9.1--.12+788"),
			Ok(SemVer::new(1, 2, 3, [Field::Identifier("---RC-SNAPSHOT"), Field::Number(12), Field::Number(9), Field::Identifier("1--"), Field::Number(12)], [Field::Number(788)])),
		);

		assert_eq!(
			SemVer::decode("9999999999999999999.999999999999999999.99999999999999999"),
			Ok(SemVer::new(9999999999999999999, 999999999999999999, 99999999999999999, [], [])),
		);

		#[cfg(feature = "std")]
		assert_eq!(
			SemVer::decode("1.2.3-0.1.2.3.4.5.6.7.8.9"),
			Ok(SemVer::new(
				1, 2, 3,
				[
					Field::Number(0),
					Field::Number(1),
					Field::Number(2),
					Field::Number(3),
					Field::Number(4),
					Field::Number(5),
					Field::Number(6),
					Field::Number(7),
					Field::Number(8),
					Field::Number(9),
				],
				[]
			)),
		);
	}	

	#[test]
	fn test_parse_err() {
		assert_eq!(
			SemVer::decode("1"),
			Err(Error::EmptyField),
		);

		assert_eq!(
			SemVer::decode("1.2"),
			Err(Error::EmptyField),
		);

		assert_eq!(
			SemVer::decode("1.2.3-0123"),
			Err(Error::LeadingZero),
		);

		assert_eq!(
			SemVer::decode("1.2.3-123.0123"),
			Err(Error::LeadingZero),
		);

		assert_eq!(
			SemVer::decode("1.1.2+.123"),
			Err(Error::EmptyField),
		);

		assert_eq!(
			SemVer::decode("+invalid"),
			Err(Error::EmptyField),
		);

		assert_eq!(
			SemVer::decode("-invalid"),
			Err(Error::EmptyField),
		);

		assert_eq!(
			SemVer::decode("-invalid+invalid"),
			Err(Error::EmptyField),
		);

		assert_eq!(
			SemVer::decode("alpha.beta.1"),
			Err(Error::InvalidChar),
		);

		assert_eq!(
			SemVer::decode("1.0.0-alpha_beta"),
			Err(Error::InvalidChar),
		);

		assert_eq!(
			SemVer::decode("1.0.0-alpha.."),
			Err(Error::EmptyField),
		);

		assert_eq!(
			SemVer::decode("1.0.0-alpha..1"),
			Err(Error::EmptyField),
		);

		assert_eq!(
			SemVer::decode("01.1.1"),
			Err(Error::LeadingZero),
		);

		assert_eq!(
			SemVer::decode("1.01.1"),
			Err(Error::LeadingZero),
		);

		assert_eq!(
			SemVer::decode("1.1.01"),
			Err(Error::LeadingZero),
		);

		assert_eq!(
			SemVer::decode("1.2.3.DEV"),
			Err(Error::InvalidChar),
		);
	}

	#[test]
	fn test_cmp() {
		fn chain(list: &[SemVer<'static>]) -> Option<usize> {
			for (i, window) in list.windows(2).enumerate() {
				let check = window[0] < window[1];
				if !check {
					return Some(i);
				}
			}

			None
		}

		assert_eq!(
			None,
			chain(&[
				SemVer::new(1, 0, 0, [], []),
				SemVer::new(2, 0, 0, [], []),
				SemVer::new(2, 1, 0, [], []),
				SemVer::new(2, 1, 1, [], []),
			]),
		);

		assert_eq!(
			None,
			chain(&[
				SemVer::new(1, 0, 0, [Field::Identifier("alpha")], []),
				SemVer::new(1, 0, 0, [], []),
			]),
		);

		assert_eq!(
			None,
			chain(&[
				SemVer::new(1, 0, 0, [Field::Identifier("alpha")], []),
				SemVer::new(1, 0, 0, [Field::Identifier("alpha"), Field::Number(1)], []),
				SemVer::new(1, 0, 0, [Field::Identifier("alpha"), Field::Identifier("beta")], []),
				SemVer::new(1, 0, 0, [Field::Identifier("beta")], []),
				SemVer::new(1, 0, 0, [Field::Identifier("beta"), Field::Number(2)], []),
				SemVer::new(1, 0, 0, [Field::Identifier("beta"), Field::Number(11)], []),
				SemVer::new(1, 0, 0, [Field::Identifier("rc"), Field::Number(1)], []),
				SemVer::new(1, 0, 0, [], []),
				SemVer::new(1, 0, 1, [], []),
			]),
		);

		assert!(SemVer::new(1, 0, 0, [], []) == SemVer::new(1, 0, 0, [], []));
		assert!(SemVer::new(1, 0, 1, [], []) == SemVer::new(1, 0, 1, [], []));
		assert!(SemVer::new(1, 0, 0, [Field::Number(10)], []) == SemVer::new(1, 0, 0, [Field::Number(10)], []));
	}

	#[test]
	fn test_semver() {
		let x = SemVer::new(1, 2, 3, [Field::Identifier("alpha"), Field::Number(10)], [Field::Identifier("meta")]);

		assert_eq!(x.major(), 1);
		assert_eq!(x.minor(), 2);
		assert_eq!(x.patch(), 3);
		assert_eq!(x.prerelease().collect::<std::vec::Vec<_>>(), std::vec![Field::Identifier("alpha"), Field::Number(10)]);
		assert_eq!(x.metadata().collect::<std::vec::Vec<_>>(), std::vec![Field::Identifier("meta")]);

		let mut string = std::string::String::new();
		x.encode(&mut string).unwrap();
		assert_eq!(string, "1.2.3-alpha.10+meta");
	}
}


