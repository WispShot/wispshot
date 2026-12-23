//! "Hide sensitive info": finds e-mail addresses, phone numbers, IBANs, card
//! numbers, Turkish ID and tax numbers and API keys / tokens in OCR output and returns
//! the boxes to hide. Checksums (IBAN mod 97, Luhn, T.C. kimlik, VKN) keep numbers
//! that only look similar from being hidden; phones and tokens use shape rules.

use crate::ocr::Word;

/// Boxes (left, top, right, bottom) to hide, in the OCR image's pixels.
pub fn find(lines: &[Vec<Word>]) -> Vec<[f32; 4]> {
    let mut out = vec![];
    for line in lines {
        // the line as one string, with each word's char range in it
        let mut raw: Vec<char> = vec![];
        let mut s: Vec<char> = vec![];
        let mut spans = vec![];
        for (w, _) in line {
            if !s.is_empty() {
                raw.push(' ');
                s.push(' ');
            }
            let a = s.len();
            raw.extend(w.chars());
            // OCR reads 0 as O and 1 as l or I: in a word made of those and digits they are digits
            let fold =
                trim(w).chars().all(|c| lookalike(c).is_ascii_digit() || matches!(c, '+' | '-' | '.' | '(' | ')'));
            s.extend(w.chars().map(|c| if fold { lookalike(c) } else { c }));
            spans.push((a, s.len()));
        }
        let mut hits: Vec<(usize, usize)> = vec![];
        for (i, &(a, b)) in spans.iter().enumerate() {
            let w = &line[i].0;
            if is_email(w) || is_token(w) {
                hits.push((a, b));
            }
        }
        // as read too: a table line in front of a number can be read as an l
        let label = mentions_phone(line);
        for text in [&s, &raw] {
            let ib = ibans(text);
            // digits inside an IBAN are not a number of their own, nor the start of the next one
            let mut no_iban = text.clone();
            ib.iter().for_each(|&(a, b)| no_iban[a..b].fill('x'));
            hits.extend(numbers(&no_iban, label));
            hits.extend(ib);
        }
        // a tax number only where the line says so: one check digit lets 1 in 10 random numbers through
        if mentions_tax(line) {
            for &(a, b) in &spans {
                let d: Vec<u8> =
                    trim(&s[a..b].iter().collect::<String>()).bytes().map(|c| c.wrapping_sub(b'0')).collect();
                if d.len() == 10 && d.iter().all(|&x| x < 10) && vkn(&d) {
                    hits.push((a, b));
                }
            }
        }
        for (a, b) in hits {
            // union of the words the match touches
            let mut r: Option<[f32; 4]> = None;
            for (i, &(wa, wb)) in spans.iter().enumerate() {
                if wa < b && a < wb {
                    let q = line[i].1;
                    r = Some(match r {
                        None => q,
                        Some(p) => [p[0].min(q[0]), p[1].min(q[1]), p[2].max(q[2]), p[3].max(q[3])],
                    });
                }
            }
            if let Some(r) = r {
                if !out.contains(&r) {
                    out.push(r);
                }
            }
        }
    }
    out
}

/// The digit that OCR may have read as this letter.
fn lookalike(c: char) -> char {
    match c {
        'O' | 'o' => '0',
        'l' | 'I' | 'ı' => '1',
        c => c,
    }
}

fn trim(w: &str) -> &str {
    w.trim_matches(|c: char| matches!(c, ',' | ';' | ':' | '(' | ')' | '"' | '\'' | '<' | '>' | '[' | ']' | '.'))
}

fn is_email(w: &str) -> bool {
    let w = trim(w);
    let Some((user, host)) = w.split_once('@') else { return false };
    let Some((name, tld)) = host.rsplit_once('.') else { return false };
    !user.is_empty() && !name.is_empty() && tld.len() >= 2 && tld.chars().all(|c| c.is_alphabetic())
}

/// API keys, tokens, secrets: known prefixes, or a long random-looking run. Both are also
/// looked for inside the word: NAME=key, "name":"key", https://host/?token=key.
fn is_token(w: &str) -> bool {
    const PREFIXES: [&str; 12] =
        ["sk-", "sk_", "pk_", "rk_", "ghp_", "gho_", "ghs_", "github_pat_", "xox", "AKIA", "AIza", "eyJ"];
    let same = |w: &str| w.chars().map(lookalike).collect::<String>();
    let digit = |p: &str| p.contains(|c: char| c.is_ascii_digit());
    let known = |p: &str| p.len() >= 16 && PREFIXES.iter().any(|x| same(p).starts_with(&same(x)));
    let sep = |c: char| "=:?&#@,;|$\\\"'`“”‘’()<>[]{}".contains(c);
    let whole = trim(w);
    if known(whole) || looks_random(whole) {
        return true;
    }
    // inside a word a digit is needed as well: /sk-learn-tutorial-intro is an ordinary link
    if w.split(|c| sep(c) || c == '/').map(trim).any(|p| known(p) && digit(p)) {
        return true;
    }
    // the sign before the key may be misread too (KEYzAKIA...): the long prefixes count anywhere
    let folded = same(w);
    let inside = |x: &&str| x.len() > 3 && folded.find(&same(x)).is_some_and(|i| folded[i..].len() >= 16);
    if digit(w) && PREFIXES.iter().any(inside) {
        return true;
    }
    let random = |part: &str| {
        // %2F and the like stand for one sign each and say nothing about the rest
        let mut bits = part.split('%');
        let mut part = bits.next().unwrap_or("").to_string();
        bits.for_each(|b| part.push_str(b.get(2..).unwrap_or("")));
        // 3000/org/repo is what follows the colon of localhost:3000/org/repo
        let port =
            |p: &str| p.split_once('/').is_some_and(|(n, _)| n.len() > 1 && n.bytes().all(|b| b.is_ascii_digit()));
        part.split(sep).any(|p| !port(p) && looks_random(p))
    };
    // the host and path of a link may look random (a commit); its login, its query and the text
    // around it are searched
    let Some((before, link)) = w.split_once("://") else { return random(w) };
    let (host, path) = link.split_at(link.find(['/', '?', '#', '"', '\'', ',', ';']).unwrap_or(link.len()));
    let login = host.rsplit_once('@').map_or("", |(l, _)| l);
    let rest = path.find(['?', '#', '"', '\'', ',', ';']).map_or("", |i| &path[i..]);
    [before, login, rest].into_iter().any(random)
}

fn looks_random(w: &str) -> bool {
    let ok = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | '+' | '=');
    if w.len() < 24 || !w.chars().all(ok) {
        return false;
    }
    // a file name (report_2026_Final.docx) is not a secret
    let ext = |e: &str| {
        (1..=5).contains(&e.len())
            && e.chars().all(|c| c.is_ascii_alphanumeric())
            && e.chars().any(|c| c.is_ascii_alphabetic())
    };
    if w.rsplit_once('.').is_some_and(|(_, e)| ext(e)) {
        return false;
    }
    // a link without its scheme (gitlab.com/org/repo/...)
    if w.split_once('/').is_some_and(|(host, _)| {
        host.contains('.') && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
    }) {
        return false;
    }
    let digits = w.chars().filter(|c| c.is_ascii_digit()).count();
    let upper = w.chars().filter(|c| c.is_ascii_uppercase()).count();
    let lower = w.chars().filter(|c| c.is_ascii_lowercase()).count();
    // random text keeps switching between upper case, lower case and digits; names and
    // paths (Projects2026, screenshot_20261111) switch only now and then
    let class = |c: char| {
        if c.is_ascii_digit() {
            0
        } else if c.is_ascii_uppercase() {
            1
        } else {
            2
        }
    };
    let al: Vec<char> = w.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let switches = al.windows(2).filter(|p| class(p[0]) != class(p[1])).count();
    digits >= 3 && upper >= 2 && lower >= 2 && switches * 5 >= al.len() * 2
}

/// Digit runs across words (with spaces, dashes, dots, parentheses): cards, IDs, phones.
/// When a whole run is not one, shorter stretches of its words are tried, so a number
/// next to another one ("TC: 10000000146 1500 TL", a card and its CVV) is still found.
/// `label`: the line says that it has a phone number.
fn numbers(s: &[char], label: bool) -> Vec<(usize, usize)> {
    let mut out = vec![];
    let mut i = 0;
    while i < s.len() {
        let next_digit = s.get(i + 1).is_some_and(|c| c.is_ascii_digit());
        if !(s[i].is_ascii_digit() || matches!(s[i], '+' | '(') && next_digit) {
            i += 1;
            continue;
        }
        let start = i;
        let mut j = i;
        let mut last_digit = i;
        while j < s.len() && (s[j].is_ascii_digit() || matches!(s[j], ' ' | '-' | '.' | '(' | ')' | '+')) {
            if s[j].is_ascii_digit() {
                last_digit = j;
            }
            j += 1;
        }
        let end = last_digit + 1;
        // the whole run, or else the longest stretch of its words that is a number
        let mut words = vec![];
        let mut a = start;
        for word in s[start..end].split(|&c| c == ' ') {
            if !word.is_empty() {
                words.push((a, a + word.len()));
            }
            a += word.len() + 1;
        }
        // from every word: a shape that fits by chance (a row number and half a card) must not
        // use up the digits of a real one. Of matches that overlap, all is hidden
        let mut hits: Vec<(usize, usize)> = vec![];
        for w in 0..words.len() {
            if let Some(e) = longest(s, &words, w, |r, d| luhn_card(r, d) || tc_kimlik(d) || phone(r, d, label)) {
                match hits.last_mut() {
                    Some(l) if w < l.1 => l.1 = l.1.max(e),
                    _ => hits.push((w, e)),
                }
            }
        }
        out.extend(hits.into_iter().map(|(a, b)| (words[a].0, words[b - 1].1)));
        i = end.max(i + 1);
    }
    out
}

/// The end (last + 1) of the longest stretch of `words` (char ranges in `s`) from `w` on that passes `ok`.
fn longest(s: &[char], words: &[(usize, usize)], w: usize, ok: impl Fn(&str, &[u8]) -> bool) -> Option<usize> {
    (w + 1..=words.len()).rev().find(|&e| {
        let run: String = s[words[w].0..words[e - 1].1].iter().collect();
        let digits: Vec<u8> = run.bytes().filter(|b| b.is_ascii_digit()).map(|b| b - b'0').collect();
        ok(&run, &digits)
    })
}

/// Lengths of the digit groups in a run.
fn groups(run: &str) -> Vec<usize> {
    run.split(|c: char| !c.is_ascii_digit()).filter(|g| !g.is_empty()).map(|g| g.len()).collect()
}

fn luhn_card(run: &str, d: &[u8]) -> bool {
    if !(13..=19).contains(&d.len()) {
        return false;
    }
    // written as one block, in fours (4111 1111 1111 1111) or the 4-6-5 of Amex
    let g = groups(run);
    let fours = g.len() > 1 && g[..g.len() - 1].iter().all(|&n| n == 4) && g[g.len() - 1] <= 4;
    if !(g.len() == 1 || fours || g == [4, 6, 5] || g == [4, 6, 4]) {
        return false;
    }
    let sum: u32 = d
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &x)| {
            let x = x as u32;
            if i % 2 == 1 {
                let y = x * 2;
                if y > 9 {
                    y - 9
                } else {
                    y
                }
            } else {
                x
            }
        })
        .sum();
    sum.is_multiple_of(10)
}

/// The line names a tax or ID number ("VKN", "Vergi No", "Kimlik No", "V.D.", "Tax ID").
fn mentions_tax(line: &[Word]) -> bool {
    line.iter().any(|(w, _)| {
        let w = trim(w).to_lowercase().replace('.', "");
        matches!(w.as_str(), "vkn" | "tckn" | "vd" | "vno" | "tax" | "vat")
            || w.starts_with("vergi")
            || w.starts_with("kimlik")
    })
}

/// The line names a phone number ("Tel:", "Telefon No", "Cep", "GSM").
fn mentions_phone(line: &[Word]) -> bool {
    line.iter().flat_map(|(w, _)| w.split(|c: char| !c.is_alphabetic() && c != '\u{307}')).any(|w| {
        let w = w.to_lowercase().replace('\u{307}', ""); // İ in lower case is i + a dot mark
        matches!(w.as_str(), "tel" | "cep" | "gsm" | "phone" | "telephone" | "mobile" | "mobil" | "whatsapp")
            || w.starts_with("telefon")
    })
}

/// Vergi kimlik numarası: 10 digits, the last one a check digit.
fn vkn(d: &[u8]) -> bool {
    if d.len() != 10 {
        return false;
    }
    let sum: u32 = (0..9)
        .map(|k| {
            let x = (d[k] as u32 + 10 - (k as u32 + 1)) % 10;
            if x == 9 {
                9
            } else {
                (x << (9 - k)) % 9
            }
        })
        .sum();
    (10 - sum % 10) % 10 == d[9] as u32
}

/// T.C. kimlik numarası: 11 digits, not starting with 0, two check digits.
fn tc_kimlik(d: &[u8]) -> bool {
    if d.len() != 11 || d[0] == 0 {
        return false;
    }
    let odd: u32 = [0, 2, 4, 6, 8].iter().map(|&i| d[i] as u32).sum();
    let even: u32 = [1, 3, 5, 7].iter().map(|&i| d[i] as u32).sum();
    let d10 = ((odd * 7 + 100 - even) % 10) as u8;
    let d11 = (d[..10].iter().map(|&x| x as u32).sum::<u32>() % 10) as u8;
    d[9] == d10 && d[10] == d11
}

fn phone(run: &str, d: &[u8], label: bool) -> bool {
    if !(10..=13).contains(&d.len()) {
        return false;
    }
    let g = groups(run);
    // a mobile number as 3-3-2-2 (532 123 45 67); IP addresses and most table rows start differently.
    // Ten digits in one block could be any number: only where the line says phone
    if g == [3, 3, 2, 2] && (label || d[0] == 5) || label && g == [10] {
        return true;
    }
    // 0.0000000001 or +1000000000 are amounts, not phone numbers
    let mut seen = [false; 10];
    d.iter().for_each(|&x| seen[x as usize] = true);
    // unless written like a Turkish number: a mobile (0555 555 03 00, +90 555...) or an area code first
    let turkish = run.starts_with('(')
        || d.strip_prefix(&[9, 0])
            .or(d.strip_prefix(&[0]))
            .is_some_and(|n| n.len() == 10 && (n[0] == 5 || run.starts_with('0') && g[0] == 4));
    let kinds = if turkish { 2 } else { 4 };
    if seen.iter().filter(|&&b| b).count() < kinds || run.starts_with("0.") || run.starts_with("0,") {
        return false;
    }
    // a date in front (01.02.2026 1234, 01.02.26 123456)
    if g.len() >= 3 && g[0] <= 2 && g[1] <= 2 && (g[2] == 4 || g[2] == 2) {
        return false;
    }
    // blocks of four are card or account digits, not a phone
    if g.len() >= 3 && g.iter().all(|&n| n == 4) {
        return false;
    }
    // +country, a leading 0 or an area code in parentheses: written like a phone
    if run.starts_with('+') || run.starts_with('0') || run.starts_with('(') {
        return true;
    }
    // otherwise only the 3-3-4 grouping (555-123-4567); dates and times group differently
    g == [3, 3, 4]
}

/// IBAN: two letters, two check digits, then up to 30 letters/digits (spaces allowed).
fn ibans(s: &[char]) -> Vec<(usize, usize)> {
    let mut out = vec![];
    let mut i = 0;
    while i + 4 <= s.len() {
        let starts_word = i == 0 || !s[i - 1].is_alphanumeric();
        if !(starts_word
            && s[i].is_ascii_alphabetic()
            && s[i + 1].is_ascii_alphabetic()
            && s[i + 2].is_ascii_digit()
            && s[i + 3].is_ascii_digit())
        {
            i += 1;
            continue;
        }
        // collect the alphanumerics, remembering where each one sits
        let mut chars = vec![];
        let mut j = i;
        while j < s.len() && chars.len() < 34 && (s[j].is_ascii_alphanumeric() || s[j] == ' ') {
            if s[j] != ' ' {
                chars.push((s[j].to_ascii_uppercase(), j));
            }
            j += 1;
        }
        // the longest prefix that passes the checksum; account numbers are mostly digits,
        // which keeps ordinary words that happen to pass mod 97 out
        let found = (15..=chars.len()).rev().find(|&n| {
            let c: Vec<char> = chars[..n].iter().map(|c| c.0).collect();
            c[4..].iter().filter(|c| c.is_ascii_alphabetic()).count() * 3 <= n && iban_ok(&c)
        });
        match found {
            Some(n) => {
                let end = chars[n - 1].1 + 1;
                out.push((i, end));
                i = end;
            }
            None => i += 1,
        }
    }
    out
}

fn iban_ok(c: &[char]) -> bool {
    // move the first four to the end, letters become 10..35, the number mod 97 must be 1
    let mut rem: u32 = 0;
    for &ch in c[4..].iter().chain(&c[..4]) {
        let v = match ch {
            '0'..='9' => ch as u32 - '0' as u32,
            'A'..='Z' => ch as u32 - 'A' as u32 + 10,
            _ => return false,
        };
        rem = if v >= 10 { (rem * 100 + v) % 97 } else { (rem * 10 + v) % 97 };
    }
    rem == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(words: &[&str]) -> Vec<Word> {
        words
            .iter()
            .enumerate()
            .map(|(i, w)| (w.to_string(), [i as f32 * 10.0, 0.0, i as f32 * 10.0 + 8.0, 10.0]))
            .collect()
    }

    fn hidden(words: &[&str]) -> Vec<[f32; 4]> {
        find(&[line(words)])
    }

    #[test]
    fn finds_sensitive_things() {
        assert_eq!(hidden(&["mail:", "efe@example.com,", "thanks"]).len(), 1);
        // a valid test IBAN, written in groups
        assert_eq!(
            hidden(&["IBAN", "TR33", "0006", "1005", "1978", "6457", "8413", "26"]),
            vec![[10.0, 0.0, 78.0, 10.0]]
        );
        assert_eq!(hidden(&["card", "4111", "1111", "1111", "1111"]).len(), 1);
        assert_eq!(hidden(&["TC:", "10000000146"]).len(), 1);
        assert_eq!(hidden(&["tel", "+90", "532", "123", "45", "67"]), vec![[10.0, 0.0, 58.0, 10.0]]);
        assert_eq!(hidden(&["key", "sk-proj-a1B2c3D4e5F6g7H8"]).len(), 1);
        assert_eq!(hidden(&["AKIAIOSFODNN7EXAMPLE"]).len(), 1);
        assert_eq!(hidden(&["call", "555-123-4567"]).len(), 1);
        assert_eq!(hidden(&["0532", "123", "45", "67"]).len(), 1);
        assert_eq!(hidden(&["(212)", "456", "78", "90"]).len(), 1);
        assert_eq!(hidden(&["0532", "111", "22", "33", "/", "0532", "444", "55", "66"]).len(), 2);
        assert_eq!(hidden(&["tr33", "0006", "1005", "1978", "6457", "8413", "26"]).len(), 1);
        assert_eq!(hidden(&["TC:", "10000000146", "1500", "TL"]), vec![[10.0, 0.0, 18.0, 10.0]]);
        assert_eq!(hidden(&["ghp_a1B2c3D4e5F6g7H8i9J0"]).len(), 1);
        assert_eq!(hidden(&["Xk9mQ2vL7pR4tW8zB3nH6jF1"]).len(), 1);
        assert_eq!(hidden(&["3782", "822463", "10005"]).len(), 1); // Amex test number
        assert_eq!(hidden(&["Kart:", "4111", "1111", "1111", "1111", "500", "TL"]), vec![[10.0, 0.0, 48.0, 10.0]]);
        assert_eq!(hidden(&["0532", "123", "45", "67", "2026"]), vec![[0.0, 0.0, 38.0, 10.0]]);
        assert_eq!(hidden(&["VKN:", "1234567890"]).len(), 1);
        assert_eq!(hidden(&["Vergi", "No:", "3982597912", "Kadıköy", "V.D."]).len(), 1);
        assert_eq!(hidden(&["Vergi", "no:", "3982597912"]).len(), 1);
        assert_eq!(hidden(&["Kimlik", "No:", "3982597912"]).len(), 1);
        assert_eq!(hidden(&["Kimlik", "no", "10000000146"]).len(), 1);
        assert_eq!(hidden(&["VERGİ", "NO", "1234567890"]).len(), 1);
    }

    #[test]
    fn a_phone_shape_does_not_use_up_a_card() {
        // the row number and the first half of the card look like a phone: the whole card goes, with it
        assert_eq!(hidden(&["01", "4539", "1488", "0343", "6467"]), vec![[0.0, 0.0, 48.0, 10.0]]);
        assert_eq!(hidden(&["05", "10000000146"]), vec![[0.0, 0.0, 18.0, 10.0]]);
        // what is left of the run is still searched for a phone
        assert_eq!(hidden(&["10000000146", "0532", "123", "45", "67"]).len(), 2);
        assert_eq!(hidden(&["0532", "123", "45", "67", "10000000146"]).len(), 2);
    }

    #[test]
    fn a_chance_checksum_leaves_no_digits_readable() {
        // eleven digits across the two phones pass as a T.C. number
        assert_eq!(hidden(&["0532", "764", "83", "42", "0533", "221", "80", "50"]), vec![[0.0, 0.0, 78.0, 10.0]]);
        // with 1005 in front, the first sixteen digits pass Luhn too: hide both readings
        assert_eq!(hidden(&["1005", "4539", "1488", "0343", "6467"]), vec![[0.0, 0.0, 48.0, 10.0]]);
        assert_eq!(hidden(&["TC", "100", "000", "001", "46"]), vec![[10.0, 0.0, 48.0, 10.0]]);
    }

    #[test]
    fn a_phone_after_a_card_is_hidden_whole() {
        // the end of the card and the start of the phone pass Luhn together
        assert_eq!(hidden(&["4111", "1111", "1111", "1111", "0532", "103", "45", "67"]), vec![[0.0, 0.0, 78.0, 10.0]]);
    }

    #[test]
    fn a_card_after_an_iban_is_found() {
        let l = ["ES91", "2100", "0418", "4502", "0005", "1332", "4539", "1085", "0343", "6464"];
        assert_eq!(hidden(&l), vec![[60.0, 0.0, 98.0, 10.0], [0.0, 0.0, 58.0, 10.0]]);
    }

    #[test]
    fn finds_phones_without_a_leading_zero() {
        assert_eq!(hidden(&["532", "123", "45", "67"]), vec![[0.0, 0.0, 38.0, 10.0]]);
        assert_eq!(hidden(&["532-123-45-67"]).len(), 1);
        // only three different digits
        assert_eq!(hidden(&["532", "222", "33", "55"]).len(), 1);
        assert_eq!(hidden(&["Tel:", "5322223355"]).len(), 1);
        for label in ["Tel", "Tel:", "Telefon:", "TELEFON", "Cep", "GSM:", "Phone", "Mobile:", "MOBİL"] {
            assert_eq!(hidden(&[label, "5321234567"]), vec![[10.0, 0.0, 18.0, 10.0]], "{label}");
        }
        assert_eq!(hidden(&["Tel:5321234567"]).len(), 1);
        // few different digits
        for w in [&["0555", "555", "03", "00"][..], &["05555550300"], &["+90", "555", "555", "55", "00"]] {
            assert_eq!(hidden(w).len(), 1, "{w:?}");
        }
        assert_eq!(hidden(&["0212", "222", "22", "00"]).len(), 1);
        assert_eq!(hidden(&["(212)", "222", "22", "00"]).len(), 1);
        assert!(hidden(&["+1", "000", "000", "000"]).is_empty());
        // no label: any ten digits; a dotted 3-3-2-2 that is an IP address
        assert!(hidden(&["Sipariş", "5321234567"]).is_empty());
        assert!(hidden(&["Hotel", "5321234567"]).is_empty());
        assert!(hidden(&["192.168.10.25"]).is_empty());
        // a table row; with a label it is a phone
        assert!(hidden(&["120", "350", "45", "20"]).is_empty());
        assert_eq!(hidden(&["Tel", "212", "456", "78", "90"]).len(), 1);
    }

    #[test]
    fn finds_keys_inside_a_word() {
        for w in [
            "AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE",
            "GITHUB_TOKEN=\"ghp_a1B2c3D4e5F6g7H8i9J0\"",
            "token:'ghp_a1B2c3D4e5F6g7H8i9J0'",
            "KEY=“AKIAIOSFODNN7EXAMPLE”",
            "{\"key\":\"sk-proj-a1B2c3D4e5F6g7H8\"}",
            "https://example.com/api?key=AIzaSyA1b2C3d4E5f6G7h8&x=1",
            "https://user:ghp_a1B2c3D4e5F6g7H8i9J0@github.com/org/repo",
            "https://example.com/hook/xoxb-123456789012-abcdef",
            "SECRET=\"Xk9mQ2vL7pR4tW8zB3nH6jF1\"",
            "https://example.com/?token=Xk9mQ2vL7pR4tW8zB3nH6jF1",
            "postgres://user:Xk9mQ2vL7pR4tW8zB3nH6jF1@db.example.com:5432/app",
            "...ghp_a1B2c3D4e5F6g7H8",
            "https://app.example/cb?code=4/0AX4XfWhk9mQ2vL7pR4tW8zB3nH6jF1",
            "\"refresh_token\":\"1//0gXk9mQ2vL7pR4tW8zB3nH6jF1\"",
            "{\"url\":\"https://example.com\",\"secret\":\"Xk9mQ2vL7pR4tW8zB3nH6jF1\"}",
            "https://example.com/a,token=Xk9mQ2vL7pR4tW8zB3nH6jF1",
            "https://example.com/?sig=Xk9mQ2vL7pR4tW8zB3nH6jF1%2Bq8Z%3D",
            "token|ghp_a1B2c3D4e5F6g7H8i9J0|",
            "SECRET=\"/Xk9mQ2vL7pR4tW8zB3nH6jF1\"",
            "eyJhbGci/OiJIUzI1NiJ9abc",
        ] {
            assert_eq!(hidden(&[w]).len(), 1, "{w}");
        }
        for w in [
            "https://gitlab.com/org/repo/commit/a1B2c3D4e5F6g7H8?file=main.rs",
            "https://example.com/?file=MyReport_2026_Final_Version3.docx",
            "sha256:a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0",
            "path=/Users/Efe/Documents/Projects2026",
            "http://localhost:3000/org/repo/commit/a1B2c3D4e5F6g7H8",
            "https://example.com/?q=T%C3%BCrk%C3%A7e%20ekran%20g%C3%B6r%C3%BCnt%C3%BCs%C3%BC",
            "localhost:3000/org/repo/commit/a1B2c3D4e5F6g7H8",
            "https://scikit.org/sk-learn-tutorial-intro",
        ] {
            assert!(hidden(&[w]).is_empty(), "{w}");
        }
    }

    #[test]
    fn letters_that_ocr_puts_for_digits() {
        assert_eq!(hidden(&["Telefon:", "0555", "555", "03", "OO"]), vec![[10.0, 0.0, 48.0, 10.0]]);
        assert_eq!(hidden(&["Kart", "4539", "l488", "O343", "6467"]), vec![[10.0, 0.0, 48.0, 10.0]]);
        assert_eq!(hidden(&["TC:", "lOOOOOOOl46"]).len(), 1);
        assert_eq!(hidden(&["TR33", "OOO6", "1005", "1978", "6457", "8413", "26"]).len(), 1);
        assert_eq!(hidden(&["KEYzAKlAlOSFODNN7EXAMPLE"]).len(), 1); // = read as z
        assert_eq!(hidden(&["AlzaSyA1b2C3d4E5f6G7h8"]).len(), 1);
        assert_eq!(hidden(&["VKN", "123456789O"]).len(), 1);
        // a table line or a cursor stuck to the number is not its first digit
        for w in ["|0532", "l0532", "I0532"] {
            assert_eq!(hidden(&[w, "123", "45", "67"]), vec![[0.0, 0.0, 38.0, 10.0]], "{w}");
        }
        assert_eq!(hidden(&["|4539", "1488", "0343", "6467"]).len(), 1);
        assert_eq!(hidden(&["|10000000146"]).len(), 1);
        assert!(hidden(&["4539", "|", "1488", "|", "0343", "|", "6467"]).is_empty());
        assert!(hidden(&["+5000000000"]).is_empty());
        assert!(hidden(&["O", "lO", "Il", "Ol", "1250", "TL"]).is_empty());
        assert!(hidden(&["l0.02.2026", "I234"]).is_empty());
    }

    #[test]
    fn leaves_ordinary_text() {
        assert!(hidden(&["Toplam", "1.250,00", "TL", "2026-11-11", "17:53"]).is_empty());
        assert!(hidden(&["TR33", "0006", "1005", "1978", "6457", "8413", "27"]).is_empty()); // bad checksum
        assert!(hidden(&["4111", "1111", "1111", "1112"]).is_empty()); // fails Luhn
        assert!(hidden(&["12345678901"]).is_empty()); // not a valid kimlik no
        assert!(hidden(&["internationalization", "configuration"]).is_empty());
        assert!(hidden(&["https://example.com/a/very/long/path/that/goes/on"]).is_empty());
        assert!(hidden(&["screenshot_20261111_190446.png"]).is_empty());
        assert!(hidden(&["MyReport_2026_Final_Version3.docx"]).is_empty());
        assert!(hidden(&["a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0"]).is_empty()); // a commit hash
        assert!(hidden(&["/Users/Efe/Documents/Projects2026"]).is_empty());
        assert!(hidden(&["0.0000000001"]).is_empty());
        assert!(hidden(&["Belge", "3982597912"]).is_empty()); // a valid tax number shape, but no word for it
        assert!(hidden(&["VKN:", "3982597913"]).is_empty()); // bad check digit
        assert!(hidden(&["+1000000000"]).is_empty());
        assert!(hidden(&["01.02.2026", "1234"]).is_empty());
        assert!(hidden(&["01.02.26", "123456"]).is_empty());
        assert!(hidden(&["Scan_2026_a1B2c3D4e5F6.mp4"]).is_empty());
        assert!(hidden(&["gitlab.com/org/repo/commit/a1B2c3D4e5F6g7H8"]).is_empty());
    }
}
