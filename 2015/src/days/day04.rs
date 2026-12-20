//! Day 4: The Ideal Stocking Stuffer
//!
//! Brute-force search for the lowest number whose MD5 hash has enough leading
//! zeroes. There is no shortcut through MD5, so the numbers are split into
//! batches and shared between threads.

use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

/// Numbers a thread claims at a time.
const BATCH: u64 = 4096;

pub fn part1(input: &str) -> Option<String> {
    Some(mine(parse(input)?, 5)?.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    Some(mine(parse(input)?, 6)?.to_string())
}

/// The secret key: a single non-empty word.
fn parse(input: &str) -> Option<&str> {
    let key = input.trim();
    (!key.is_empty() && !key.contains(char::is_whitespace)).then_some(key)
}

/// Lowest positive number that, appended to `key`, gives an MD5 hash starting
/// with at least `zeroes` hexadecimal zeroes.
fn mine(key: &str, zeroes: u32) -> Option<u64> {
    let next_batch = AtomicU64::new(0);
    let best = AtomicU64::new(u64::MAX);
    let threads = thread::available_parallelism().map_or(1, |n| n.get());

    // Batches are claimed in ascending order, and a claimed batch is abandoned
    // only once it can't beat `best`, so the lowest match is always found.
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let start = next_batch.fetch_add(1, Ordering::Relaxed) * BATCH + 1;
                    if start > best.load(Ordering::Relaxed) {
                        break;
                    }
                    if let Some(found) = search(key, start..start + BATCH, zeroes) {
                        best.fetch_min(found, Ordering::Relaxed);
                    }
                }
            });
        }
    });

    Some(best.into_inner()).filter(|&number| number != u64::MAX)
}

fn search(key: &str, mut numbers: std::ops::Range<u64>, zeroes: u32) -> Option<u64> {
    let mut message = key.as_bytes().to_vec();
    numbers.find(|number| {
        message.truncate(key.len());
        write!(message, "{number}").expect("writing to a Vec never fails");
        // Each hexadecimal digit is four bits.
        u128::from_be_bytes(md5(&message)).leading_zeros() >= zeroes * 4
    })
}

/// Left-rotation amounts, four per round, repeated through the round.
const SHIFTS: [[u32; 4]; 4] = [
    [7, 12, 17, 22],
    [5, 9, 14, 20],
    [4, 11, 16, 23],
    [6, 10, 15, 21],
];

/// `floor(2^32 * |sin(i + 1)|)` for each step `i`, as specified by RFC 1321.
#[rustfmt::skip]
const SINES: [u32; 64] = [
    0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
    0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
    0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
    0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
    0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
    0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
    0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
    0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
];

/// MD5 digest of `message` (RFC 1321).
fn md5(message: &[u8]) -> [u8; 16] {
    let mut state = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];
    let (blocks, rest) = message.as_chunks::<64>();
    for block in blocks {
        compress(&mut state, block);
    }

    // Padding: a 1 bit, zeroes, then the message length in bits. It spills into
    // a second block when the length doesn't fit after the remaining bytes.
    let mut tail = [0; 128];
    tail[..rest.len()].copy_from_slice(rest);
    tail[rest.len()] = 0x80;
    let end = if rest.len() < 56 { 64 } else { 128 };
    let bits = (message.len() as u64).wrapping_mul(8);
    tail[end - 8..end].copy_from_slice(&bits.to_le_bytes());
    for block in tail[..end].as_chunks::<64>().0 {
        compress(&mut state, block);
    }

    let mut digest = [0; 16];
    for (bytes, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        *bytes = word.to_le_bytes();
    }
    digest
}

/// Mix one 64-byte block into the state.
fn compress(state: &mut [u32; 4], block: &[u8; 64]) {
    let mut words = [0; 16];
    for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_le_bytes(*bytes);
    }

    let mut mixed = *state;
    round::<0>(&mut mixed, &words, |i| i, |b, c, d| (b & c) | (!b & d));
    round::<1>(
        &mut mixed,
        &words,
        |i| 5 * i + 1,
        |b, c, d| (d & b) | (!d & c),
    );
    round::<2>(&mut mixed, &words, |i| 3 * i + 5, |b, c, d| b ^ c ^ d);
    round::<3>(&mut mixed, &words, |i| 7 * i, |b, c, d| c ^ (b | !d));

    for (word, mixed) in state.iter_mut().zip(mixed) {
        *word = word.wrapping_add(mixed);
    }
}

/// One round of 16 steps. `index` picks the message word for each step (modulo
/// 16) and `mix` is the round's bitwise function.
#[inline(always)]
fn round<const ROUND: usize>(
    state: &mut [u32; 4],
    words: &[u32; 16],
    index: impl Fn(usize) -> usize,
    mix: impl Fn(u32, u32, u32) -> u32,
) {
    let [mut a, mut b, mut c, mut d] = *state;
    for i in 0..16 {
        let sum = a
            .wrapping_add(mix(b, c, d))
            .wrapping_add(SINES[ROUND * 16 + i])
            .wrapping_add(words[index(i) % 16]);
        let rotated = sum.rotate_left(SHIFTS[ROUND][i % 4]);
        (a, b, c, d) = (d, b.wrapping_add(rotated), b, c);
    }
    *state = [a, b, c, d];
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex_md5(message: &str) -> String {
        format!("{:032x}", u128::from_be_bytes(md5(message.as_bytes())))
    }

    /// Test vectors from RFC 1321; the last two need a second block.
    #[test]
    fn md5_known_digests() {
        let alphabet = "abcdefghijklmnopqrstuvwxyz";
        let alphanumeric = format!("{}{alphabet}0123456789", alphabet.to_uppercase());
        assert_eq!(hex_md5(""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hex_md5("abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(hex_md5(alphabet), "c3fcd3d76192e4007dfb496cca67e13b");
        assert_eq!(hex_md5(&alphanumeric), "d174ab98d277d9f5a5611c2c9f419d9f");
        assert_eq!(
            hex_md5(&"1234567890".repeat(8)),
            "57edf4a22be3c955ac49da2e2107b67a"
        );
    }

    #[test]
    fn part1_examples() {
        let Some(examples) = crate::example("4-test.txt") else {
            return;
        };
        for line in examples.lines() {
            let (key, expected) = line.split_once(' ').expect("key and answer");
            assert_eq!(part1(key).as_deref(), Some(expected), "key {key}");
        }
    }

    #[test]
    fn rejects_bad_keys() {
        assert_eq!(part1("\n"), None);
        assert_eq!(part1("two words\n"), None);
    }
}
