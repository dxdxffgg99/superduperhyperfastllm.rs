use anyhow::{Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use data_encoding::BASE32;
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::{
    collections::BTreeMap,
    io::{Read, Write},
};
use unicode_normalization::UnicodeNormalization;
use unicode_script::UnicodeScript;
use unicode_segmentation::UnicodeSegmentation;

type Sizes = BTreeMap<String, usize>;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Evidence {
    pub answer: String,
    scripts: Vec<String>,
    words: usize,
    nfc: String,
    nfkd: String,
    encodings: BTreeMap<String, String>,
    fingerprints: BTreeMap<String, String>,
    compressed_bytes: Sizes,
    serialized_bytes: Sizes,
}

impl Evidence {
    pub fn collect(answer: &str) -> Result<Self> {
        let bytes = answer.as_bytes();
        Ok(Self {
            answer: answer.into(),
            scripts: answer
                .chars()
                .map(|c| c.script().short_name().to_owned())
                .collect(),
            words: answer.unicode_words().count(),
            nfc: answer.nfc().collect(),
            nfkd: answer.nfkd().collect(),
            encodings: BTreeMap::from([
                ("base32".into(), BASE32.encode(bytes)),
                ("base58".into(), bs58::encode(bytes).into_string()),
                ("base64".into(), STANDARD.encode(bytes)),
                ("hex".into(), hex::encode(bytes)),
            ]),
            fingerprints: fingerprints(bytes),
            compressed_bytes: compress(bytes)?,
            serialized_bytes: serialize(answer)?,
        })
    }
}

// Historical curiosities for the exhibit. Never used for authentication.
fn fingerprints(bytes: &[u8]) -> BTreeMap<String, String> {
    BTreeMap::from([
        ("crc32".into(), format!("{:08x}", crc32fast::hash(bytes))),
        ("md5".into(), hex::encode(md5::Md5::digest(bytes))),
        ("sha1".into(), hex::encode(sha1::Sha1::digest(bytes))),
        ("sha256".into(), hex::encode(sha2::Sha256::digest(bytes))),
        ("sha512".into(), hex::encode(sha2::Sha512::digest(bytes))),
        (
            "sha3-256".into(),
            hex::encode(sha3::Sha3_256::digest(bytes)),
        ),
        (
            "blake2b".into(),
            hex::encode(blake2::Blake2b512::digest(bytes)),
        ),
        ("blake3".into(), blake3::hash(bytes).to_hex().to_string()),
        (
            "ripemd160".into(),
            hex::encode(ripemd::Ripemd160::digest(bytes)),
        ),
    ])
}

fn serialize(answer: &str) -> Result<Sizes> {
    let mut cbor = Vec::new();
    ciborium::into_writer(answer, &mut cbor)?;
    Ok(BTreeMap::from([
        ("cbor".into(), cbor.len()),
        ("json".into(), serde_json::to_vec(answer)?.len()),
        ("yaml".into(), serde_yaml::to_string(answer)?.len()),
        ("ron".into(), ron::to_string(answer)?.len()),
        ("messagepack".into(), rmp_serde::to_vec(answer)?.len()),
        ("postcard".into(), postcard::to_allocvec(answer)?.len()),
    ]))
}

fn compress(bytes: &[u8]) -> Result<Sizes> {
    let mut sizes = Sizes::new();
    let mut record = |name: &str, packed: &[u8], restored: Vec<u8>| -> Result<()> {
        ensure!(restored == bytes, "{name} introduced knowledge");
        sizes.insert(name.into(), packed.len());
        Ok(())
    };

    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    gzip.write_all(bytes)?;
    let gzip = gzip.finish()?;
    let mut restored = Vec::new();
    flate2::read::GzDecoder::new(gzip.as_slice()).read_to_end(&mut restored)?;
    record("gzip", &gzip, restored)?;

    let zstd = zstd::stream::encode_all(bytes, 3)?;
    record("zstd", &zstd, zstd::stream::decode_all(zstd.as_slice())?)?;

    let mut brotli = Vec::new();
    brotli::CompressorWriter::new(&mut brotli, 4096, 5, 22).write_all(bytes)?;
    let mut restored = Vec::new();
    brotli::Decompressor::new(brotli.as_slice(), 4096).read_to_end(&mut restored)?;
    record("brotli", &brotli, restored)?;

    let lz4 = lz4_flex::compress_prepend_size(bytes);
    record("lz4", &lz4, lz4_flex::decompress_size_prepended(&lz4)?)?;

    let snap = snap::raw::Encoder::new().compress_vec(bytes)?;
    record(
        "snappy",
        &snap,
        snap::raw::Decoder::new().decompress_vec(&snap)?,
    )?;
    Ok(sizes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_empty_answers_survive_the_round_trip() {
        for answer in ["", "idontknow", "모르겠어요 🦀"] {
            let exhibit = Evidence::collect(answer).unwrap();
            assert_eq!(exhibit.compressed_bytes.len(), 5);
            assert_eq!(exhibit.serialized_bytes.len(), 6);
            assert_eq!(exhibit.fingerprints.len(), 9);
            assert_eq!(
                STANDARD.decode(&exhibit.encodings["base64"]).unwrap(),
                answer.as_bytes()
            );
        }
    }
}
