//! # Protocol::Descriptor: the compiled schema, decoded
//!
//! ## What this is
//!
//! A reader for the `FileDescriptorSet` `Build.rs` emits to `OUT_DIR`. It
//! decodes the protobuf wire format directly instead of depending on the same
//! generator that produced the file, so the inventory it reports is an
//! independent witness: if `prost` changed how it names or lays out a method,
//! this reader would disagree and the tests would fail.
//!
//! ## Why it exists
//!
//! The RPC table in the handoff is a lexical scan of `.proto` text. Field
//! numbers, streaming directions and resolved type references only exist in
//! the compiled descriptor. This module turns those facts into values other
//! modules and tests can assert on.
//!
//! ## What it refuses
//!
//! - An unreadable descriptor: a truncated varint, a length past the buffer, or
//!   an unsupported wire type stops the walk and returns what was decoded so
//!   far - it never invents a field.
//! - A second schema authority: there is no hand-written message table here.
//!   Every name comes from [`Artifact`].

/// The compiled `FileDescriptorSet` for `Proto/Vine.proto`, written by the
/// build script.
///
/// Named `Artifact` rather than `Bytes` on purpose: a constant named `Bytes`
/// turns every `Bytes:&[u8]` parameter in this module into a refutable const
/// pattern.
pub const Artifact:&[u8] =
	include_bytes!(concat!(env!("OUT_DIR"), "/VineDescriptor.bin"));

/// One `FileDescriptorProto`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct File {

	pub Name:String,

	pub Package:String,

	pub Syntax:String,

	pub Messages:Vec<Message>,

	pub Enums:Vec<Enumeration>,

	pub Services:Vec<Service>,
}

/// One `DescriptorProto`, flattened with its fully qualified name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {

	pub Name:String,

	/// `Package.Outer.Inner` - the name a `type_name` reference carries
	/// (without its leading dot).
	pub FullName:String,

	pub Fields:Vec<Field>,

	pub Oneofs:Vec<String>,

	pub Nested:Vec<Message>,

	pub Enums:Vec<Enumeration>,

	/// True for a synthetic map-entry message. Its name is an implementation
	/// detail of the generator, not an application type.
	pub MapEntry:bool,
}

/// One `FieldDescriptorProto`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Field {

	pub Name:String,

	pub JSONName:String,

	pub Number:u32,

	/// 1 optional, 2 required, 3 repeated.
	pub Label:u32,

	/// The `FieldDescriptorProto.Type` number (1 double ... 14 enum, 18
	/// bytes).
	pub Type:u32,

	/// Resolved message/enum name for a message or enum field, else empty.
	pub TypeName:String,

	pub OneofIndex:Option<u32>,

	pub Proto3Optional:bool,
}

/// One `EnumDescriptorProto`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Enumeration {

	pub Name:String,

	pub FullName:String,

	pub Values:Vec<(String, i32)>,
}

/// One `ServiceDescriptorProto`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Service {

	pub Name:String,

	pub Methods:Vec<Method>,
}

/// One `MethodDescriptorProto`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Method {

	pub Name:String,

	/// Fully qualified input message, without the leading dot.
	pub InputType:String,

	/// Fully qualified output message, without the leading dot.
	pub OutputType:String,

	pub ClientStreaming:bool,

	pub ServerStreaming:bool,
}

#[cfg(test)]
impl Field {

	/// The protobuf scalar type name for this field, or `"message"` /
	/// `"enum"` for a resolved reference.
	pub fn TypeName(&self) -> &'static str {
		match self.Type {
			1 => "double",

			2 => "float",

			3 => "int64",

			4 => "uint64",

			5 => "int32",

			6 => "fixed64",

			7 => "fixed32",

			8 => "bool",

			9 => "string",

			10 => "group",

			11 => "message",

			12 => "bytes",

			13 => "uint32",

			14 => "enum",

			15 => "sfixed32",

			16 => "sfixed64",

			17 => "sint32",

			18 => "sint64",

			_ => "unknown",
		}
	}
}

/// Decode the embedded descriptor set.
pub fn Files() -> Vec<File> { ParseSet(Artifact) }

/// Decode a `FileDescriptorSet` from `Encoded`.
///
/// A malformed byte sequence stops the walk at the last complete field; the
/// caller sees what could be read rather than a fabricated record.
pub fn ParseSet(Bytes:&[u8]) -> Vec<File> {

	let mut Reader = Reader::New(Bytes);

	let mut Files = Vec::new();

	while let Some((Field, Wire)) = Reader.Tag() {
		if Field == 1 && Wire == 2 {
			match Reader.BytesField() {
				Some(Encoded) => {
					match ParseFile(Encoded) {
						Some(File) => {
							Files.push(File);
						},

						None => {},
					}
				},

				None => break,
			}
		} else if Reader.Skip(Wire).is_none() {
			break;
		}
	}

	Files
}

fn ParseFile(Bytes:&[u8]) -> Option<File> {

	let mut Reader = Reader::New(Bytes);

	let mut File = File::default();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => File.Name = Text(Reader.BytesField()?),

			(2, 2) => File.Package = Text(Reader.BytesField()?),

			(4, 2) => {
				let Nested =
					ParseMessage(Reader.BytesField()?, &File.Package, "")?;

				File.Messages.push(Nested);
			},

			(5, 2) => {
				let Enumeration =
					ParseEnumeration(Reader.BytesField()?, &File.Package, "")?;

				File.Enums.push(Enumeration);
			},

			(6, 2) => File.Services.push(ParseService(Reader.BytesField()?)?),

			(12, 2) => File.Syntax = Text(Reader.BytesField()?),

			_ => Reader.Skip(Wire)?,
		}
	}

	Some(File)
}

fn ParseMessage(Bytes:&[u8], Package:&str, Parent:&str) -> Option<Message> {

	let mut Reader = Reader::New(Bytes);

	let mut Message = Message::default();

	let mut MapEntry = false;

	let mut NestedRaw:Vec<&[u8]> = Vec::new();

	let mut EnumsRaw:Vec<&[u8]> = Vec::new();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Message.Name = Text(Reader.BytesField()?),

			(2, 2) => Message.Fields.push(ParseField(Reader.BytesField()?)?),

			(3, 2) => NestedRaw.push(Reader.BytesField()?),

			(4, 2) => EnumsRaw.push(Reader.BytesField()?),

			(7, 2) => {
				let Options = Reader.BytesField()?;

				MapEntry = ParseMessageOptions(Options)?;
			},

			(8, 2) => {
				Message.Oneofs.push(ParseOneof(Reader.BytesField()?)?);
			},

			_ => Reader.Skip(Wire)?,
		}
	}

	Message.MapEntry = MapEntry;

	let Prefix = if Parent.is_empty() {
		Package.to_string()
	} else {
		format!("{}.{}", Package, Parent)
	};

	Message.FullName = Join(&Prefix, &Message.Name);

	let ChildParent = if Parent.is_empty() {
		Message.Name.clone()
	} else {
		format!("{}.{}", Parent, Message.Name)
	};

	// Nested names resolve against this message's own name, which is only
	// known now, so the raw bytes are decoded here rather than in the loop.
	for Encoded in NestedRaw {
		Message.Nested.push(ParseMessage(Encoded, Package, &ChildParent)?);
	}

	for Encoded in EnumsRaw {
		Message.Enums.push(ParseEnumeration(Encoded, Package, &ChildParent)?);
	}

	Some(Message)
}

fn ParseMessageOptions(Bytes:&[u8]) -> Option<bool> {

	let mut Reader = Reader::New(Bytes);

	let mut MapEntry = false;

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(7, 0) => MapEntry = Reader.Varint()? != 0,

			_ => Reader.Skip(Wire)?,
		}
	}

	Some(MapEntry)
}

fn ParseField(Bytes:&[u8]) -> Option<Field> {

	let mut Reader = Reader::New(Bytes);

	let mut Field = Field::default();

	while let Some((Tag, Wire)) = Reader.Tag() {
		match (Tag, Wire) {
			(1, 2) => Field.Name = Text(Reader.BytesField()?),

			(3, 0) => Field.Number = Reader.Varint()? as u32,

			(4, 0) => Field.Label = Reader.Varint()? as u32,

			(5, 0) => Field.Type = Reader.Varint()? as u32,

			(6, 2) => Field.TypeName = TrimDot(Reader.BytesField()?),

			(9, 0) => Field.OneofIndex = Some(Reader.Varint()? as u32),

			(10, 2) => Field.JSONName = Text(Reader.BytesField()?),

			(17, 0) => Field.Proto3Optional = Reader.Varint()? != 0,

			_ => Reader.Skip(Wire)?,
		}
	}

	Some(Field)
}

fn ParseEnumeration(
	Bytes:&[u8],

	Package:&str,

	Parent:&str,
) -> Option<Enumeration> {

	let mut Reader = Reader::New(Bytes);

	let mut Enumeration = Enumeration::default();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Enumeration.Name = Text(Reader.BytesField()?),

			(2, 2) => {
				Enumeration.Values.push(ParseEnumValue(Reader.BytesField()?)?);
			},

			_ => Reader.Skip(Wire)?,
		}
	}

	let Prefix = if Parent.is_empty() {
		Package.to_string()
	} else {
		format!("{}.{}", Package, Parent)
	};

	Enumeration.FullName = Join(&Prefix, &Enumeration.Name);

	Some(Enumeration)
}

fn ParseEnumValue(Bytes:&[u8]) -> Option<(String, i32)> {

	let mut Reader = Reader::New(Bytes);

	let mut Name = String::new();

	let mut Number = 0i32;

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Name = Text(Reader.BytesField()?),

			(2, 0) => Number = Reader.Varint()? as i32,

			_ => Reader.Skip(Wire)?,
		}
	}

	Some((Name, Number))
}

fn ParseService(Bytes:&[u8]) -> Option<Service> {

	let mut Reader = Reader::New(Bytes);

	let mut Service = Service::default();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Service.Name = Text(Reader.BytesField()?),

			(2, 2) => Service.Methods.push(ParseMethod(Reader.BytesField()?)?),

			_ => Reader.Skip(Wire)?,
		}
	}

	Some(Service)
}

fn ParseMethod(Bytes:&[u8]) -> Option<Method> {

	let mut Reader = Reader::New(Bytes);

	let mut Method = Method::default();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Method.Name = Text(Reader.BytesField()?),

			(2, 2) => Method.InputType = TrimDot(Reader.BytesField()?),

			(3, 2) => Method.OutputType = TrimDot(Reader.BytesField()?),

			(5, 0) => Method.ClientStreaming = Reader.Varint()? != 0,

			(6, 0) => Method.ServerStreaming = Reader.Varint()? != 0,

			_ => Reader.Skip(Wire)?,
		}
	}

	Some(Method)
}

fn ParseOneof(Bytes:&[u8]) -> Option<String> {

	let mut Reader = Reader::New(Bytes);

	let mut Name = String::new();

	while let Some((Field, Wire)) = Reader.Tag() {
		match (Field, Wire) {
			(1, 2) => Name = Text(Reader.BytesField()?),

			_ => Reader.Skip(Wire)?,
		}
	}

	Some(Name)
}

fn Join(Prefix:&str, Name:&str) -> String {

	if Prefix.is_empty() {
		Name.to_string()
	} else {
		format!("{}.{}", Prefix, Name)
	}
}

fn TrimDot(Bytes:&[u8]) -> String {

	let Text = String::from_utf8_lossy(Bytes);

	Text.strip_prefix('.').unwrap_or(&Text).to_string()
}

/// A descriptor string field. Invalid UTF-8 is replaced rather than rejected:
/// the schema is compiler-produced, and a lossy name is still evidence.
fn Text(Bytes:&[u8]) -> String { String::from_utf8_lossy(Bytes).into_owned() }

/// Every message in the set, including nested messages and map entries.
pub fn Messages(Files:&[File]) -> Vec<Message> {

	fn Walk(Message:&Message, Out:&mut Vec<Message>) {
		Out.push(Message.clone());

		for Nested in &Message.Nested {
			Walk(Nested, Out);
		}
	}

	let mut Out = Vec::new();

	for File in Files {
		for Message in &File.Messages {
			Walk(Message, &mut Out);
		}
	}

	Out
}

/// Every service and method in the set.
pub fn Methods(Files:&[File]) -> Vec<(String, Method)> {

	let mut Out = Vec::new();

	for File in Files {
		for Service in &File.Services {
			for Method in &Service.Methods {
				Out.push((Service.Name.clone(), Method.clone()));
			}
		}
	}

	Out
}

struct Reader<'a> {

	Bytes:&'a [u8],

	Offset:usize,
}

impl<'a> Reader<'a> {

	fn New(Bytes:&'a [u8]) -> Self { Self { Bytes, Offset:0 } }

	fn Tag(&mut self) -> Option<(u32, u8)> {
		let Key = self.Varint()?;

		let Field = (Key >> 3) as u32;

		let Wire = (Key & 0x07) as u8;

		if Field == 0 {
			return None;
		}

		Some((Field, Wire))
	}

	fn Varint(&mut self) -> Option<u64> {
		let mut Result = 0u64;

		let mut Shift = 0u32;

		loop {
			let Byte = *self.Bytes.get(self.Offset)?;

			self.Offset += 1;

			Result |= u64::from(Byte & 0x7F) << Shift;

			if Byte & 0x80 == 0 {
				return Some(Result);
			}

			Shift += 7;

			if Shift >= 64 {
				return None;
			}
		}
	}

	fn BytesField(&mut self) -> Option<&'a [u8]> {
		let Length = usize::try_from(self.Varint()?).ok()?;

		let End = self.Offset.checked_add(Length)?;

		let Slice = self.Bytes.get(self.Offset..End)?;

		self.Offset = End;

		Some(Slice)
	}

	fn Skip(&mut self, Wire:u8) -> Option<()> {
		match Wire {
			0 => {
				self.Varint()?;
			},

			1 => {
				self.Offset = self.Offset.checked_add(8)?;

				if self.Offset > self.Bytes.len() {
					return None;
				}
			},

			2 => {
				self.BytesField()?;
			},

			5 => {
				self.Offset = self.Offset.checked_add(4)?;

				if self.Offset > self.Bytes.len() {
					return None;
				}
			},

			_ => return None,
		}

		Some(())
	}
}

#[cfg(test)]
mod Tests {

	use super::*;

	fn Set() -> Vec<File> { Files() }

	#[test]
	fn DescriptorIsPresent() {
		assert!(!Artifact.is_empty());
	}

	#[test]
	fn PackageAndSyntaxAreVineProto3() {
		let Files = Set();

		assert_eq!(Files.len(), 1);

		assert_eq!(Files[0].Package, "Vine");

		assert_eq!(Files[0].Syntax, "proto3");
	}

	#[test]
	fn ServicesAreTheTwoDeclared() {
		let Files = Set();

		let Names:Vec<String> =
			Files[0].Services.iter().map(|S| S.Name.clone()).collect();

		assert_eq!(Names, vec!["MountainService", "CocoonService"]);
	}

	#[test]
	fn MethodCountsMatchTheSchema() {
		let Files = Set();

		let Methods = Methods(&Files);

		let Mountain = Files[0]
			.Services
			.iter()
			.find(|S| S.Name == "MountainService")
			.map(|S| S.Methods.len())
			.unwrap_or(0);

		let Cocoon = Files[0]
			.Services
			.iter()
			.find(|S| S.Name == "CocoonService")
			.map(|S| S.Methods.len())
			.unwrap_or(0);

		println!(
			"descriptor: files={} methods={} mountain={} cocoon={} \
			 messages={} enums={}",
			Files.len(),

			Methods.len(),

			Mountain,

			Cocoon,

			Messages(&Files).len(),

			Files[0].Enums.len()
		);

		assert_eq!(Mountain, 4);

		assert_eq!(Cocoon, 120);

		assert_eq!(Methods.len(), 124);
	}

	#[test]
	fn EveryMethodTypeResolvesToADeclaredMessage() {
		let Files = Set();

		let Declared:std::collections::HashSet<String> =
			Messages(&Files).into_iter().map(|M| M.FullName).collect();

		for (Service, Method) in Methods(&Files) {
			assert!(
				Declared.contains(&Method.InputType),

				"{}::{} input {} is not a declared message",

				Service,

				Method.Name,

				Method.InputType
			);

			assert!(
				Declared.contains(&Method.OutputType),

				"{}::{} output {} is not a declared message",

				Service,

				Method.Name,

				Method.OutputType
			);
		}
	}

	#[test]
	fn TheTwoStreamingMethodsAreDeclaredInBothDirections() {
		let Files = Set();

		let Streams:Vec<(String, String, bool, bool)> = Methods(&Files)
			.into_iter()
			.filter(|(_, M)| M.ClientStreaming || M.ServerStreaming)
			.map(|(S, M)| (S, M.Name, M.ClientStreaming, M.ServerStreaming))
			.collect();

		assert_eq!(Streams.len(), 2);

		for (Service, Name, Client, Server) in &Streams {
			println!(
				"stream: {}::{} client={} server={}",

				Service, Name, Client, Server
			);

			assert!(
				*Client && *Server,
				"{}::{} is not bidirectional",

				Service,

				Name
			);
		}

		assert!(Streams.iter().any(|(S, M, ..)| {
			S == "MountainService" && M == "OpenChannelFromCocoon"
		}));

		assert!(Streams.iter().any(|(S, M, ..)| {
			S == "CocoonService" && M == "OpenChannelFromMountain"
		}));
	}

	#[test]
	fn EnvelopeFieldsKeepTheirTags() {
		let Files = Set();

		let Envelope = Messages(&Files)
			.into_iter()
			.find(|M| M.Name == "Envelope")
			.expect("Envelope is declared");

		let Tags:Vec<(String, u32)> = Envelope
			.Fields
			.iter()
			.map(|F| (F.Name.clone(), F.Number))
			.collect();

		assert_eq!(
			Tags,

			vec![
				("notification".to_string(), 1),

				("request".to_string(), 2),

				("response".to_string(), 3),

				("cancel".to_string(), 4),

				("ChannelId".to_string(), 5),
			]
		);

		assert_eq!(Envelope.Oneofs, vec!["payload".to_string()]);
	}

	#[test]
	fn StatResponseKeepsItsFourTags() {
		let Files = Set();

		let Stat = Messages(&Files)
			.into_iter()
			.find(|M| M.Name == "StatResponse")
			.expect("StatResponse is declared");

		let Tags:Vec<(String, u32, &'static str)> = Stat
			.Fields
			.iter()
			.map(|F| (F.Name.clone(), F.Number, F.TypeName()))
			.collect();

		assert_eq!(
			Tags,

			vec![
				("IsFile".to_string(), 1, "bool"),

				("IsDirectory".to_string(), 2, "bool"),

				("Size".to_string(), 3, "uint64"),

				("Mtime".to_string(), 4, "uint64"),
			]
		);
	}

	#[test]
	fn TopLevelMessageAndEnumCountsAreRecorded() {
		let Files = Set();

		println!(
			"top-level: messages={} enums={}",

			Files[0].Messages.len(),

			Files[0].Enums.len()
		);

		assert_eq!(Files[0].Messages.len(), 182);

		assert_eq!(Files[0].Enums.len(), 3);
	}

	#[test]
	fn EveryFieldHasAPositiveNumber() {
		for Message in Messages(&Set()) {
			for Field in &Message.Fields {
				assert!(
					Field.Number > 0,

					"{}::{} has field number 0",

					Message.FullName,

					Field.Name
				);
			}
		}
	}

	#[test]
	fn TruncatedInputStopsInsteadOfPanicking() {
		let Files = ParseSet(&Artifact[..Artifact.len() / 2]);

		// A truncated descriptor may decode fewer files; it must never panic
		// and must never produce a file it could not read.
		assert!(Files.len() <= 1);
	}

	#[test]
	fn EmptyInputDecodesToNoFiles() {
		assert!(ParseSet(&[]).is_empty());
	}
}
