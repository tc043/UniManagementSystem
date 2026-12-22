//! `java.lang.String` operations with Java's exact semantics.

/// `String.trim()`: removes leading and trailing chars `<= U+0020`.
pub fn trim(s: &str) -> String {
    s.trim_matches(|c: char| c <= ' ').to_string()
}

/// Characters whose case mapping in Java 21 (Unicode 15.0, `en` locale)
/// differs from Rust's: letters added in later Unicode versions, which
/// Java leaves unchanged, and the one-char `Character` mappings that are
/// not the full string mapping. Columns: char, `toUpperCase` of it as a
/// string, `toLowerCase` as a string, `Character.toUpperCase`,
/// `Character.toLowerCase`. Generated from `number_oracle.tsv`; the oracle
/// test checks every code point.
/// One row of `CASE_EXCEPTIONS`.
type CaseRow = (char, &'static str, &'static str, char, char);

const CASE_EXCEPTIONS: [CaseRow; 138] = [
    ('\u{130}', "\u{130}", "i\u{307}", '\u{130}', 'i'),
    ('\u{19B}', "\u{19B}", "\u{19B}", '\u{19B}', '\u{19B}'),
    ('\u{264}', "\u{264}", "\u{264}", '\u{264}', '\u{264}'),
    ('\u{1C89}', "\u{1C89}", "\u{1C89}", '\u{1C89}', '\u{1C89}'),
    ('\u{1C8A}', "\u{1C8A}", "\u{1C8A}", '\u{1C8A}', '\u{1C8A}'),
    (
        '\u{1F80}',
        "\u{1F08}\u{399}",
        "\u{1F80}",
        '\u{1F88}',
        '\u{1F80}',
    ),
    (
        '\u{1F81}',
        "\u{1F09}\u{399}",
        "\u{1F81}",
        '\u{1F89}',
        '\u{1F81}',
    ),
    (
        '\u{1F82}',
        "\u{1F0A}\u{399}",
        "\u{1F82}",
        '\u{1F8A}',
        '\u{1F82}',
    ),
    (
        '\u{1F83}',
        "\u{1F0B}\u{399}",
        "\u{1F83}",
        '\u{1F8B}',
        '\u{1F83}',
    ),
    (
        '\u{1F84}',
        "\u{1F0C}\u{399}",
        "\u{1F84}",
        '\u{1F8C}',
        '\u{1F84}',
    ),
    (
        '\u{1F85}',
        "\u{1F0D}\u{399}",
        "\u{1F85}",
        '\u{1F8D}',
        '\u{1F85}',
    ),
    (
        '\u{1F86}',
        "\u{1F0E}\u{399}",
        "\u{1F86}",
        '\u{1F8E}',
        '\u{1F86}',
    ),
    (
        '\u{1F87}',
        "\u{1F0F}\u{399}",
        "\u{1F87}",
        '\u{1F8F}',
        '\u{1F87}',
    ),
    (
        '\u{1F90}',
        "\u{1F28}\u{399}",
        "\u{1F90}",
        '\u{1F98}',
        '\u{1F90}',
    ),
    (
        '\u{1F91}',
        "\u{1F29}\u{399}",
        "\u{1F91}",
        '\u{1F99}',
        '\u{1F91}',
    ),
    (
        '\u{1F92}',
        "\u{1F2A}\u{399}",
        "\u{1F92}",
        '\u{1F9A}',
        '\u{1F92}',
    ),
    (
        '\u{1F93}',
        "\u{1F2B}\u{399}",
        "\u{1F93}",
        '\u{1F9B}',
        '\u{1F93}',
    ),
    (
        '\u{1F94}',
        "\u{1F2C}\u{399}",
        "\u{1F94}",
        '\u{1F9C}',
        '\u{1F94}',
    ),
    (
        '\u{1F95}',
        "\u{1F2D}\u{399}",
        "\u{1F95}",
        '\u{1F9D}',
        '\u{1F95}',
    ),
    (
        '\u{1F96}',
        "\u{1F2E}\u{399}",
        "\u{1F96}",
        '\u{1F9E}',
        '\u{1F96}',
    ),
    (
        '\u{1F97}',
        "\u{1F2F}\u{399}",
        "\u{1F97}",
        '\u{1F9F}',
        '\u{1F97}',
    ),
    (
        '\u{1FA0}',
        "\u{1F68}\u{399}",
        "\u{1FA0}",
        '\u{1FA8}',
        '\u{1FA0}',
    ),
    (
        '\u{1FA1}',
        "\u{1F69}\u{399}",
        "\u{1FA1}",
        '\u{1FA9}',
        '\u{1FA1}',
    ),
    (
        '\u{1FA2}',
        "\u{1F6A}\u{399}",
        "\u{1FA2}",
        '\u{1FAA}',
        '\u{1FA2}',
    ),
    (
        '\u{1FA3}',
        "\u{1F6B}\u{399}",
        "\u{1FA3}",
        '\u{1FAB}',
        '\u{1FA3}',
    ),
    (
        '\u{1FA4}',
        "\u{1F6C}\u{399}",
        "\u{1FA4}",
        '\u{1FAC}',
        '\u{1FA4}',
    ),
    (
        '\u{1FA5}',
        "\u{1F6D}\u{399}",
        "\u{1FA5}",
        '\u{1FAD}',
        '\u{1FA5}',
    ),
    (
        '\u{1FA6}',
        "\u{1F6E}\u{399}",
        "\u{1FA6}",
        '\u{1FAE}',
        '\u{1FA6}',
    ),
    (
        '\u{1FA7}',
        "\u{1F6F}\u{399}",
        "\u{1FA7}",
        '\u{1FAF}',
        '\u{1FA7}',
    ),
    (
        '\u{1FB3}',
        "\u{391}\u{399}",
        "\u{1FB3}",
        '\u{1FBC}',
        '\u{1FB3}',
    ),
    (
        '\u{1FC3}',
        "\u{397}\u{399}",
        "\u{1FC3}",
        '\u{1FCC}',
        '\u{1FC3}',
    ),
    (
        '\u{1FF3}',
        "\u{3A9}\u{399}",
        "\u{1FF3}",
        '\u{1FFC}',
        '\u{1FF3}',
    ),
    ('\u{A7CB}', "\u{A7CB}", "\u{A7CB}", '\u{A7CB}', '\u{A7CB}'),
    ('\u{A7CC}', "\u{A7CC}", "\u{A7CC}", '\u{A7CC}', '\u{A7CC}'),
    ('\u{A7CD}', "\u{A7CD}", "\u{A7CD}", '\u{A7CD}', '\u{A7CD}'),
    ('\u{A7CE}', "\u{A7CE}", "\u{A7CE}", '\u{A7CE}', '\u{A7CE}'),
    ('\u{A7CF}', "\u{A7CF}", "\u{A7CF}", '\u{A7CF}', '\u{A7CF}'),
    ('\u{A7D2}', "\u{A7D2}", "\u{A7D2}", '\u{A7D2}', '\u{A7D2}'),
    ('\u{A7D3}', "\u{A7D3}", "\u{A7D3}", '\u{A7D3}', '\u{A7D3}'),
    ('\u{A7D4}', "\u{A7D4}", "\u{A7D4}", '\u{A7D4}', '\u{A7D4}'),
    ('\u{A7D5}', "\u{A7D5}", "\u{A7D5}", '\u{A7D5}', '\u{A7D5}'),
    ('\u{A7DA}', "\u{A7DA}", "\u{A7DA}", '\u{A7DA}', '\u{A7DA}'),
    ('\u{A7DB}', "\u{A7DB}", "\u{A7DB}", '\u{A7DB}', '\u{A7DB}'),
    ('\u{A7DC}', "\u{A7DC}", "\u{A7DC}", '\u{A7DC}', '\u{A7DC}'),
    (
        '\u{10D50}',
        "\u{10D50}",
        "\u{10D50}",
        '\u{10D50}',
        '\u{10D50}',
    ),
    (
        '\u{10D51}',
        "\u{10D51}",
        "\u{10D51}",
        '\u{10D51}',
        '\u{10D51}',
    ),
    (
        '\u{10D52}',
        "\u{10D52}",
        "\u{10D52}",
        '\u{10D52}',
        '\u{10D52}',
    ),
    (
        '\u{10D53}',
        "\u{10D53}",
        "\u{10D53}",
        '\u{10D53}',
        '\u{10D53}',
    ),
    (
        '\u{10D54}',
        "\u{10D54}",
        "\u{10D54}",
        '\u{10D54}',
        '\u{10D54}',
    ),
    (
        '\u{10D55}',
        "\u{10D55}",
        "\u{10D55}",
        '\u{10D55}',
        '\u{10D55}',
    ),
    (
        '\u{10D56}',
        "\u{10D56}",
        "\u{10D56}",
        '\u{10D56}',
        '\u{10D56}',
    ),
    (
        '\u{10D57}',
        "\u{10D57}",
        "\u{10D57}",
        '\u{10D57}',
        '\u{10D57}',
    ),
    (
        '\u{10D58}',
        "\u{10D58}",
        "\u{10D58}",
        '\u{10D58}',
        '\u{10D58}',
    ),
    (
        '\u{10D59}',
        "\u{10D59}",
        "\u{10D59}",
        '\u{10D59}',
        '\u{10D59}',
    ),
    (
        '\u{10D5A}',
        "\u{10D5A}",
        "\u{10D5A}",
        '\u{10D5A}',
        '\u{10D5A}',
    ),
    (
        '\u{10D5B}',
        "\u{10D5B}",
        "\u{10D5B}",
        '\u{10D5B}',
        '\u{10D5B}',
    ),
    (
        '\u{10D5C}',
        "\u{10D5C}",
        "\u{10D5C}",
        '\u{10D5C}',
        '\u{10D5C}',
    ),
    (
        '\u{10D5D}',
        "\u{10D5D}",
        "\u{10D5D}",
        '\u{10D5D}',
        '\u{10D5D}',
    ),
    (
        '\u{10D5E}',
        "\u{10D5E}",
        "\u{10D5E}",
        '\u{10D5E}',
        '\u{10D5E}',
    ),
    (
        '\u{10D5F}',
        "\u{10D5F}",
        "\u{10D5F}",
        '\u{10D5F}',
        '\u{10D5F}',
    ),
    (
        '\u{10D60}',
        "\u{10D60}",
        "\u{10D60}",
        '\u{10D60}',
        '\u{10D60}',
    ),
    (
        '\u{10D61}',
        "\u{10D61}",
        "\u{10D61}",
        '\u{10D61}',
        '\u{10D61}',
    ),
    (
        '\u{10D62}',
        "\u{10D62}",
        "\u{10D62}",
        '\u{10D62}',
        '\u{10D62}',
    ),
    (
        '\u{10D63}',
        "\u{10D63}",
        "\u{10D63}",
        '\u{10D63}',
        '\u{10D63}',
    ),
    (
        '\u{10D64}',
        "\u{10D64}",
        "\u{10D64}",
        '\u{10D64}',
        '\u{10D64}',
    ),
    (
        '\u{10D65}',
        "\u{10D65}",
        "\u{10D65}",
        '\u{10D65}',
        '\u{10D65}',
    ),
    (
        '\u{10D70}',
        "\u{10D70}",
        "\u{10D70}",
        '\u{10D70}',
        '\u{10D70}',
    ),
    (
        '\u{10D71}',
        "\u{10D71}",
        "\u{10D71}",
        '\u{10D71}',
        '\u{10D71}',
    ),
    (
        '\u{10D72}',
        "\u{10D72}",
        "\u{10D72}",
        '\u{10D72}',
        '\u{10D72}',
    ),
    (
        '\u{10D73}',
        "\u{10D73}",
        "\u{10D73}",
        '\u{10D73}',
        '\u{10D73}',
    ),
    (
        '\u{10D74}',
        "\u{10D74}",
        "\u{10D74}",
        '\u{10D74}',
        '\u{10D74}',
    ),
    (
        '\u{10D75}',
        "\u{10D75}",
        "\u{10D75}",
        '\u{10D75}',
        '\u{10D75}',
    ),
    (
        '\u{10D76}',
        "\u{10D76}",
        "\u{10D76}",
        '\u{10D76}',
        '\u{10D76}',
    ),
    (
        '\u{10D77}',
        "\u{10D77}",
        "\u{10D77}",
        '\u{10D77}',
        '\u{10D77}',
    ),
    (
        '\u{10D78}',
        "\u{10D78}",
        "\u{10D78}",
        '\u{10D78}',
        '\u{10D78}',
    ),
    (
        '\u{10D79}',
        "\u{10D79}",
        "\u{10D79}",
        '\u{10D79}',
        '\u{10D79}',
    ),
    (
        '\u{10D7A}',
        "\u{10D7A}",
        "\u{10D7A}",
        '\u{10D7A}',
        '\u{10D7A}',
    ),
    (
        '\u{10D7B}',
        "\u{10D7B}",
        "\u{10D7B}",
        '\u{10D7B}',
        '\u{10D7B}',
    ),
    (
        '\u{10D7C}',
        "\u{10D7C}",
        "\u{10D7C}",
        '\u{10D7C}',
        '\u{10D7C}',
    ),
    (
        '\u{10D7D}',
        "\u{10D7D}",
        "\u{10D7D}",
        '\u{10D7D}',
        '\u{10D7D}',
    ),
    (
        '\u{10D7E}',
        "\u{10D7E}",
        "\u{10D7E}",
        '\u{10D7E}',
        '\u{10D7E}',
    ),
    (
        '\u{10D7F}',
        "\u{10D7F}",
        "\u{10D7F}",
        '\u{10D7F}',
        '\u{10D7F}',
    ),
    (
        '\u{10D80}',
        "\u{10D80}",
        "\u{10D80}",
        '\u{10D80}',
        '\u{10D80}',
    ),
    (
        '\u{10D81}',
        "\u{10D81}",
        "\u{10D81}",
        '\u{10D81}',
        '\u{10D81}',
    ),
    (
        '\u{10D82}',
        "\u{10D82}",
        "\u{10D82}",
        '\u{10D82}',
        '\u{10D82}',
    ),
    (
        '\u{10D83}',
        "\u{10D83}",
        "\u{10D83}",
        '\u{10D83}',
        '\u{10D83}',
    ),
    (
        '\u{10D84}',
        "\u{10D84}",
        "\u{10D84}",
        '\u{10D84}',
        '\u{10D84}',
    ),
    (
        '\u{10D85}',
        "\u{10D85}",
        "\u{10D85}",
        '\u{10D85}',
        '\u{10D85}',
    ),
    (
        '\u{16EA0}',
        "\u{16EA0}",
        "\u{16EA0}",
        '\u{16EA0}',
        '\u{16EA0}',
    ),
    (
        '\u{16EA1}',
        "\u{16EA1}",
        "\u{16EA1}",
        '\u{16EA1}',
        '\u{16EA1}',
    ),
    (
        '\u{16EA2}',
        "\u{16EA2}",
        "\u{16EA2}",
        '\u{16EA2}',
        '\u{16EA2}',
    ),
    (
        '\u{16EA3}',
        "\u{16EA3}",
        "\u{16EA3}",
        '\u{16EA3}',
        '\u{16EA3}',
    ),
    (
        '\u{16EA4}',
        "\u{16EA4}",
        "\u{16EA4}",
        '\u{16EA4}',
        '\u{16EA4}',
    ),
    (
        '\u{16EA5}',
        "\u{16EA5}",
        "\u{16EA5}",
        '\u{16EA5}',
        '\u{16EA5}',
    ),
    (
        '\u{16EA6}',
        "\u{16EA6}",
        "\u{16EA6}",
        '\u{16EA6}',
        '\u{16EA6}',
    ),
    (
        '\u{16EA7}',
        "\u{16EA7}",
        "\u{16EA7}",
        '\u{16EA7}',
        '\u{16EA7}',
    ),
    (
        '\u{16EA8}',
        "\u{16EA8}",
        "\u{16EA8}",
        '\u{16EA8}',
        '\u{16EA8}',
    ),
    (
        '\u{16EA9}',
        "\u{16EA9}",
        "\u{16EA9}",
        '\u{16EA9}',
        '\u{16EA9}',
    ),
    (
        '\u{16EAA}',
        "\u{16EAA}",
        "\u{16EAA}",
        '\u{16EAA}',
        '\u{16EAA}',
    ),
    (
        '\u{16EAB}',
        "\u{16EAB}",
        "\u{16EAB}",
        '\u{16EAB}',
        '\u{16EAB}',
    ),
    (
        '\u{16EAC}',
        "\u{16EAC}",
        "\u{16EAC}",
        '\u{16EAC}',
        '\u{16EAC}',
    ),
    (
        '\u{16EAD}',
        "\u{16EAD}",
        "\u{16EAD}",
        '\u{16EAD}',
        '\u{16EAD}',
    ),
    (
        '\u{16EAE}',
        "\u{16EAE}",
        "\u{16EAE}",
        '\u{16EAE}',
        '\u{16EAE}',
    ),
    (
        '\u{16EAF}',
        "\u{16EAF}",
        "\u{16EAF}",
        '\u{16EAF}',
        '\u{16EAF}',
    ),
    (
        '\u{16EB0}',
        "\u{16EB0}",
        "\u{16EB0}",
        '\u{16EB0}',
        '\u{16EB0}',
    ),
    (
        '\u{16EB1}',
        "\u{16EB1}",
        "\u{16EB1}",
        '\u{16EB1}',
        '\u{16EB1}',
    ),
    (
        '\u{16EB2}',
        "\u{16EB2}",
        "\u{16EB2}",
        '\u{16EB2}',
        '\u{16EB2}',
    ),
    (
        '\u{16EB3}',
        "\u{16EB3}",
        "\u{16EB3}",
        '\u{16EB3}',
        '\u{16EB3}',
    ),
    (
        '\u{16EB4}',
        "\u{16EB4}",
        "\u{16EB4}",
        '\u{16EB4}',
        '\u{16EB4}',
    ),
    (
        '\u{16EB5}',
        "\u{16EB5}",
        "\u{16EB5}",
        '\u{16EB5}',
        '\u{16EB5}',
    ),
    (
        '\u{16EB6}',
        "\u{16EB6}",
        "\u{16EB6}",
        '\u{16EB6}',
        '\u{16EB6}',
    ),
    (
        '\u{16EB7}',
        "\u{16EB7}",
        "\u{16EB7}",
        '\u{16EB7}',
        '\u{16EB7}',
    ),
    (
        '\u{16EB8}',
        "\u{16EB8}",
        "\u{16EB8}",
        '\u{16EB8}',
        '\u{16EB8}',
    ),
    (
        '\u{16EBB}',
        "\u{16EBB}",
        "\u{16EBB}",
        '\u{16EBB}',
        '\u{16EBB}',
    ),
    (
        '\u{16EBC}',
        "\u{16EBC}",
        "\u{16EBC}",
        '\u{16EBC}',
        '\u{16EBC}',
    ),
    (
        '\u{16EBD}',
        "\u{16EBD}",
        "\u{16EBD}",
        '\u{16EBD}',
        '\u{16EBD}',
    ),
    (
        '\u{16EBE}',
        "\u{16EBE}",
        "\u{16EBE}",
        '\u{16EBE}',
        '\u{16EBE}',
    ),
    (
        '\u{16EBF}',
        "\u{16EBF}",
        "\u{16EBF}",
        '\u{16EBF}',
        '\u{16EBF}',
    ),
    (
        '\u{16EC0}',
        "\u{16EC0}",
        "\u{16EC0}",
        '\u{16EC0}',
        '\u{16EC0}',
    ),
    (
        '\u{16EC1}',
        "\u{16EC1}",
        "\u{16EC1}",
        '\u{16EC1}',
        '\u{16EC1}',
    ),
    (
        '\u{16EC2}',
        "\u{16EC2}",
        "\u{16EC2}",
        '\u{16EC2}',
        '\u{16EC2}',
    ),
    (
        '\u{16EC3}',
        "\u{16EC3}",
        "\u{16EC3}",
        '\u{16EC3}',
        '\u{16EC3}',
    ),
    (
        '\u{16EC4}',
        "\u{16EC4}",
        "\u{16EC4}",
        '\u{16EC4}',
        '\u{16EC4}',
    ),
    (
        '\u{16EC5}',
        "\u{16EC5}",
        "\u{16EC5}",
        '\u{16EC5}',
        '\u{16EC5}',
    ),
    (
        '\u{16EC6}',
        "\u{16EC6}",
        "\u{16EC6}",
        '\u{16EC6}',
        '\u{16EC6}',
    ),
    (
        '\u{16EC7}',
        "\u{16EC7}",
        "\u{16EC7}",
        '\u{16EC7}',
        '\u{16EC7}',
    ),
    (
        '\u{16EC8}',
        "\u{16EC8}",
        "\u{16EC8}",
        '\u{16EC8}',
        '\u{16EC8}',
    ),
    (
        '\u{16EC9}',
        "\u{16EC9}",
        "\u{16EC9}",
        '\u{16EC9}',
        '\u{16EC9}',
    ),
    (
        '\u{16ECA}',
        "\u{16ECA}",
        "\u{16ECA}",
        '\u{16ECA}',
        '\u{16ECA}',
    ),
    (
        '\u{16ECB}',
        "\u{16ECB}",
        "\u{16ECB}",
        '\u{16ECB}',
        '\u{16ECB}',
    ),
    (
        '\u{16ECC}',
        "\u{16ECC}",
        "\u{16ECC}",
        '\u{16ECC}',
        '\u{16ECC}',
    ),
    (
        '\u{16ECD}',
        "\u{16ECD}",
        "\u{16ECD}",
        '\u{16ECD}',
        '\u{16ECD}',
    ),
    (
        '\u{16ECE}',
        "\u{16ECE}",
        "\u{16ECE}",
        '\u{16ECE}',
        '\u{16ECE}',
    ),
    (
        '\u{16ECF}',
        "\u{16ECF}",
        "\u{16ECF}",
        '\u{16ECF}',
        '\u{16ECF}',
    ),
    (
        '\u{16ED0}',
        "\u{16ED0}",
        "\u{16ED0}",
        '\u{16ED0}',
        '\u{16ED0}',
    ),
    (
        '\u{16ED1}',
        "\u{16ED1}",
        "\u{16ED1}",
        '\u{16ED1}',
        '\u{16ED1}',
    ),
    (
        '\u{16ED2}',
        "\u{16ED2}",
        "\u{16ED2}",
        '\u{16ED2}',
        '\u{16ED2}',
    ),
    (
        '\u{16ED3}',
        "\u{16ED3}",
        "\u{16ED3}",
        '\u{16ED3}',
        '\u{16ED3}',
    ),
];

fn case_exception(c: char) -> Option<&'static CaseRow> {
    CASE_EXCEPTIONS
        .binary_search_by_key(&c, |e| e.0)
        .ok()
        .and_then(|i| CASE_EXCEPTIONS.get(i))
}

/// Maps a string run by run: runs without exception characters go through
/// Rust's full mapping (which keeps its context rules, like the Greek
/// final sigma), exception characters through the table.
fn map_case(
    s: &str,
    whole: fn(&str) -> String,
    pick: fn(&'static CaseRow) -> &'static str,
) -> String {
    if !s.chars().any(|c| case_exception(c).is_some()) {
        return whole(s);
    }
    let mut out = String::new();
    let mut run = String::new();
    for c in s.chars() {
        match case_exception(c) {
            Some(e) => {
                out.push_str(&whole(&run));
                run.clear();
                out.push_str(pick(e));
            }
            None => run.push(c),
        }
    }
    out.push_str(&whole(&run));
    out
}

/// `String.toUpperCase()` in the `en` locale.
pub fn upper(s: &str) -> String {
    map_case(s, str::to_uppercase, |e| e.1)
}

/// `String.toLowerCase()` in the `en` locale.
pub fn lower(s: &str) -> String {
    map_case(s, str::to_lowercase, |e| e.2)
}

/// `Character.toUpperCase(int)`: the one-to-one mapping (a character whose
/// full mapping is several characters, like `ß`, maps to itself).
pub fn simple_upper(c: char) -> char {
    if let Some(e) = case_exception(c) {
        return e.3;
    }
    let mut it = c.to_uppercase();
    match (it.next(), it.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

/// `Character.toLowerCase(int)`: the one-to-one mapping.
pub fn simple_lower(c: char) -> char {
    if let Some(e) = case_exception(c) {
        return e.4;
    }
    let mut it = c.to_lowercase();
    match (it.next(), it.next()) {
        (Some(l), None) => l,
        _ => c,
    }
}

/// `String.equalsIgnoreCase`: same UTF-16 length, and each pair of code
/// points is equal, or equal after `Character.toUpperCase`, or after
/// `Character.toUpperCase` then `Character.toLowerCase`.
pub fn eq_ignore_case(a: &str, b: &str) -> bool {
    jlen(a) == jlen(b)
        && a.chars().count() == b.chars().count()
        && a.chars().zip(b.chars()).all(|(x, y)| {
            if x == y {
                return true;
            }
            let (ux, uy) = (simple_upper(x), simple_upper(y));
            ux == uy || simple_lower(ux) == simple_lower(uy)
        })
}

/// `String.split(literal)` for a literal (non-regex) separator: trailing
/// empty strings are removed, and no match returns the whole input.
pub fn split(s: &str, sep: &str) -> Vec<String> {
    if !s.contains(sep) {
        return vec![s.to_string()];
    }
    let mut parts: Vec<String> = s.split(sep).map(str::to_string).collect();
    while parts.last().is_some_and(String::is_empty) {
        parts.pop();
    }
    parts
}

/// Length in UTF-16 code units, as `String.length()` counts.
pub fn jlen(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// `String.substring(begin, end)`, indexed in UTF-16 code units. A surrogate
/// pair cut in half becomes `?`, which is what Java prints for the lone half.
pub fn substring(s: &str, begin: usize, end: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    let Some(part) = units.get(begin..end) else {
        super::crash(&format!(
            "java.lang.StringIndexOutOfBoundsException: begin {begin}, end {end}, length {}",
            units.len()
        ));
    };
    char::decode_utf16(part.iter().copied())
        .map(|c| c.unwrap_or('?'))
        .collect()
}

/// `String.format("%-Ns", s)`: left-justify in a field of `width`.
pub fn left(s: &str, width: usize) -> String {
    let len = jlen(s);
    if len >= width {
        s.to_string()
    } else {
        format!("{s}{}", " ".repeat(width - len))
    }
}

/// `String.format("%Ns", s)`: right-justify in a field of `width`.
pub fn right(s: &str, width: usize) -> String {
    let len = jlen(s);
    if len >= width {
        s.to_string()
    } else {
        format!("{}{s}", " ".repeat(width - len))
    }
}

/// `str.matches("^\\d+$")`: one or more ASCII digits.
pub fn is_ascii_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// `str.matches("[A-Z]{n}")`.
pub fn is_upper_letters(s: &str, n: usize) -> bool {
    s.chars().count() == n && s.chars().all(|c| c.is_ascii_uppercase())
}

/// `str.matches("[A-Z]{4}\\d{4}")`.
pub fn is_course_code(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    chars.len() == 8
        && chars[..4].iter().all(char::is_ascii_uppercase)
        && chars[4..].iter().all(char::is_ascii_digit)
}

/// `str.matches("^(.+)@(.+)$")`: some `@` with at least one character on
/// each side. `.` excludes line terminators.
pub fn is_email(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    if chars
        .iter()
        .any(|&c| matches!(c, '\n' | '\r' | '\u{0085}' | '\u{2028}' | '\u{2029}'))
    {
        return false;
    }
    chars
        .iter()
        .enumerate()
        .any(|(i, &c)| c == '@' && i > 0 && i + 1 < chars.len())
}

/// Java's `"" + x` for a nullable string.
pub fn or_null(s: Option<&str>) -> String {
    s.unwrap_or("null").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_drops_trailing_empties() {
        assert_eq!(split("a b", " "), vec!["a", "b"]);
        assert_eq!(split(" a", " "), vec!["", "a"]);
        assert_eq!(split("a  ", " "), vec!["a"]);
        assert!(split(" ", " ").is_empty());
        assert_eq!(split("", " "), vec![""]);
    }

    #[test]
    fn substring_counts_utf16_units() {
        assert_eq!(substring("abcdef", 1, 4), "bcd");
        assert_eq!(
            substring("\u{1f600}\u{1f600}ab", 0, 4),
            "\u{1f600}\u{1f600}"
        );
        assert_eq!(substring("\u{1f600}\u{1f600}ab", 0, 3), "\u{1f600}?");
        assert_eq!(substring("\u{1f600}ab", 1, 3), "?a");
    }

    #[test]
    fn trim_matches_java() {
        assert_eq!(trim("\u{1}a \t"), "a");
        assert_eq!(trim("\u{a0}a"), "\u{a0}a");
    }

    #[test]
    fn email_regex() {
        assert!(is_email("a@b"));
        assert!(is_email("@a@b"));
        assert!(!is_email("@b"));
        assert!(!is_email("a@"));
    }
}
