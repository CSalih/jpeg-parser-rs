// The listed markers are the only ones that you need to support.
// You can assume that the used Files ONLY contain these markers.

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Marker {
    StartOfImage,
    ApplicationDefaultHeader,
    QuantizationTable,
    StartOfFrame,
    DefineHuffmanTable,
    StartOfScan,
    EndOfImage,
}
impl Marker {
    pub fn from_bytes(bytes: [u8; 2]) -> Option<Self> {
        match u16::from_be_bytes(bytes) {
            0xffd8 => Some(Self::StartOfImage),
            0xffe0 => Some(Self::ApplicationDefaultHeader),
            0xffdb => Some(Self::QuantizationTable),
            0xffc0 => Some(Self::StartOfFrame),
            0xffc4 => Some(Self::DefineHuffmanTable),
            0xffda => Some(Self::StartOfScan),
            0xffd9 => Some(Self::EndOfImage),
            _ => None,
        }
    }
}
