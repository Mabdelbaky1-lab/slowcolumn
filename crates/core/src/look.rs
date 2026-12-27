//! The second look. It reads the values of a few columns and answers two kinds of questions:
//! how far a program without an index has to read until it finds each key, and whether the conditions of a better formula hold in this file.
//! No value leaves this module: only numbers of cells, yes or no, and the address of the first cell that breaks a condition.

use crate::book::Book;
use crate::inflate::{unpack, Meter};
use crate::sheet;
use crate::source::{Problem, Source};
use crate::xml::{plain, Reader, Tag, Walk};
use crate::zip::Zip;
use alloc::{collections::BTreeMap, string::String, vec, vec::Vec};

pub const EMPTY: u16 = 0;
pub const NUMBER: u16 = 1;
pub const TEXT: u16 = 2;
pub const YES_NO: u16 = 3;
pub const ERROR: u16 = 4;
/// A formula whose result is not in the file, or a value that this reader does not understand.
pub const UNSEEN: u16 = 5;
/// A text without a letter, the usual result of `=IF(x,"",y)`. It looks empty, but `""*1` is an error.
pub const VOID: u16 = 6;
const KIND: u16 = 7;
/// A number that is not whole. For a date: it has a time of day.
pub const PART: u16 = 8;
/// A text that a condition would read as a number, a date, a time, TRUE, FALSE or an error.
pub const LOOKS: u16 = 8;
/// Holds `*`, `?` or `~`.
pub const WILD: u16 = 16;
/// Begins with `<`, `>` or `=`.
pub const SIGN: u16 = 32;
/// Holds signs that nobody sees: direction marks, zero-width signs, the Arabic tatweel.
pub const ODD: u16 = 64;
/// Longer than 255 letters.
pub const LONG: u16 = 128;
/// Digits beside one word: "Shop 07", "7B". Only on a computer whose sign of money is that word it is a number.
pub const TAGGED: u16 = 256;

/// The values of one column, from row `r0` on.
pub struct Strip {
    r0: u32,
    kinds: Vec<u16>,
    /// Numbers as they are, texts as a number that is equal for equal texts.
    values: Vec<u64>,
}
impl Strip {
    fn get(&self, row: u32) -> (u16, u64) {
        match row.checked_sub(self.r0).and_then(|i| Some((*self.kinds.get(i as usize)?, self.values[i as usize]))) {
            Some(x) => x,
            None => (EMPTY, 0),
        }
    }
}

/// Everything that the second look has to fetch: for each column the first and the last row.
#[derive(Default)]
pub struct Wishes(pub BTreeMap<(u16, u32), (u32, u32)>);
impl Wishes {
    pub fn add(&mut self, sheet: u16, col: u32, r0: u32, r1: u32) {
        if r0 <= r1 {
            let e = self.0.entry((sheet, col)).or_insert((r0, r1));
            *e = (e.0.min(r0), e.1.max(r1));
        }
    }
    pub fn cells(&self) -> u64 {
        self.0.values().map(|r| (r.1 - r.0 + 1) as u64).sum()
    }
}
pub struct Values(BTreeMap<(u16, u32), Strip>, Folds);
/// Texts that can be written in another way (hamza, vowel signs, wide letters ...): their number, and the number of the plain spelling.
/// Whether the real program calls two such spellings equal in `A=x` and different in a condition is not known.
/// `true`: the plain spelling has only the letters A to Z, digits and simple signs.
pub type Folds = BTreeMap<u64, (u64, bool)>;

/// Takes the wanted cells of one sheet out of the reader.
pub struct Taker<'a> {
    strips: Vec<Option<Strip>>,
    texts: &'a [(u64, u16)],
    folds: Folds,
}
impl Taker<'_> {
    pub fn take(&mut self, col: u32, row: u32, kind: &[u8], value: Option<&[u8]>, inline: Option<&str>, formula: bool) {
        let Some(Some(s)) = self.strips.get_mut(col as usize) else { return };
        let Some(i) = row.checked_sub(s.r0).map(|i| i as usize).filter(|i| *i < s.kinds.len()) else { return };
        let word = |v: &[u8]| core::str::from_utf8(v).ok().map(String::from);
        let mut fold = |t: &str| {
            let x = text(t);
            if let Some(f) = folded(t) {
                self.folds.insert(x.1, f);
            }
            x
        };
        let (k, v) = match (kind, value, inline) {
            (_, _, Some(t)) => fold(t),
            (_, None, _) if formula => (UNSEEN, 0),
            (_, None, _) => return,
            (b"s", Some(v), _) => match crate::xml::whole(v).and_then(|n| self.texts.get(usize::try_from(n).ok()?)) {
                Some(t) => (t.1, t.0),
                None => (UNSEEN, 0),
            },
            (b"str", Some(v), _) => {
                let mut o = Vec::new();
                plain(v, &mut o);
                fold(&String::from_utf8_lossy(&o))
            }
            (b"b", Some(v), _) => (YES_NO, (v == b"1") as u64),
            (b"e", ..) => (ERROR, 0),
            (_, Some(v), _) => match word(v).and_then(|v| v.trim().parse::<f64>().ok()) {
                Some(x) => {
                    // 15 digits: more of them do not survive in the text of a condition
                    let whole = x.abs() < 1.0e15 && x as i64 as f64 == x;
                    (NUMBER | if whole { 0 } else { PART }, (x + 0.0).to_bits())
                }
                // An empty `<v/>` is an empty cell, or the missing result of a formula.
                None if v.is_empty() && !formula => return,
                None => (UNSEEN, 0),
            },
        };
        s.kinds[i] = k;
        s.values[i] = v;
    }
}

const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];

/// Names of months, signs of money and marks of time in other languages. Together with a digit such a text can be a date, a time or an amount
/// for a program with the region format of that country. A word too many only costs an advice, a word too few could make a wrong one.
const ELSEWHERE: &str = "يناير فبراير مارس أبريل ابريل إبريل مايو يونيو يوليو أغسطس اغسطس سبتمبر أكتوبر اكتوبر نوفمبر ديسمبر كانون شباط آذار نيسان أيار حزيران تموز آب أيلول \
    تشرين محرم صفر ربيع جماد رجب شعبان رمضان شوال القعدة الحجة ر.س د.إ ج.م ر.ع ر.ق د.ك د.ب د.ع د.ا د.أ د.ل د.ت د.ج د.م ل.س ل.ل ر.ي ج.س ريال درهم جنيه دينار ليرة \
    januar februar märz mai juni juli august oktober dezember jänner okt dez janvier février mars avril juin juillet août septembre octobre novembre décembre fév déc \
    enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre ene gennaio febbraio aprile maggio giugno luglio settembre ottobre dicembre \
    janeiro fevereiro março maio junho julho setembro outubro dezembro januari februari maart april mei augustus ocak şubat mart nisan mayıs haziran temmuz ağustos \
    eylül ekim kasım aralık января февраля марта апреля мая июня июля августа сентября октября ноября декабря stycznia lutego marca kwietnia maja czerwca lipca \
    sierpnia września października listopada grudnia جنوری فروری مارچ اپریل مئی جون جولائی اگست ستمبر اکتوبر دسمبر";
/// Marks that stand directly beside a number and make it an amount or a time of day. Whole words only. The three-letter codes are those of ISO 4217.
const BESIDE: &str = "ص م kr kr. chf fr fr. sfr rs rs. r rm rp ksh tsh ush k kč zł ft lei лв лв. руб руб. ден дин дин. din din. tl b/. s/ s/. bs q l c$ r$ a$ nt$ hk$ s$ us$ rd$ j$ \
    aed afn all amd ang aoa ars aud awg azn bam bbd bdt bgn bhd bif bmd bnd bob brl bsd btn bwp byn bzd cad cdf chf clp cny cop crc cuc cup cve czk djf dkk dop dzd egp ern etb eur fjd fkp \
    gbp gel ghs gip gmd gnf gtq gyd hkd hnl hrk htg huf idr ils inr iqd irr isk jmd jod jpy kes kgs khr kmf kpw krw kwd kyd kzt lak lbp lkr lrd lsl lyd mad mdl mga mkd mmk mnt mop mru mur mvr \
    mwk mxn myr mzn nad ngn nio nok npr nzd omr pab pen pgk php pkr pln pyg qar ron rsd rub rwf sar sbd scr sdg sek sgd shp sle sll sos srd ssp stn svc syp szl thb tjs tmt tnd top try ttd twd \
    tzs uah ugx usd uyu uzs ves vnd vuv wst xaf xcd xof xpf yer zar zmw zwl a.m a.m. p.m p.m. vorm nachm";

/// TRUE and FALSE in other languages. In such an Excel a condition takes the word for the truth value and leaves the text out, `A=x` finds the text.
const TRUTH: &str =
    "wahr falsch vrai faux verdadero falso vero verdadeiro waar onwaar prawda fałsz истина ложь істина хибність pravda nepravda igaz hamis tosi epätosi sant falskt sann usann sand falsk \
    doğru yanliş yanlış adevărat fals istina laž";

/// The letters of the block U+FE80, each with the number of its forms: so a text looks that somebody has copied from a PDF.
const FORMS: &str = "ء1آ2أ2ؤ2إ2ئ4ا2ب4ة2ت4ث4ج4ح4خ4د2ذ2ر2ز2س4ش4ص4ض4ط4ظ4ع4غ4ف4ق4ك4ل4م4ن4ه4و2ى2ي4";
/// The usual letters for one that is drawn in its form.
fn usual(c: char) -> [Option<char>; 2] {
    match c {
        '\u{FEF5}'..='\u{FEFC}' => [Some('ل'), Some('ا')],
        '\u{FE80}'..='\u{FEF4}' => {
            let mut left = c as u32 - 0xFE80;
            let mut all = FORMS.chars();
            while let (Some(letter), Some(n)) = (all.next(), all.next().and_then(|n| n.to_digit(10))) {
                if left < n {
                    return [Some(letter), None];
                }
                left -= n;
            }
            [Some(c), None]
        }
        c => [Some(c), None],
    }
}

/// Would a condition take this text for a number, a date, a time or a truth value? In doubt yes. The answer is `LOOKS`, `TAGGED` or 0.
fn looks(t: &str) -> u16 {
    let t = t.trim();
    if t.is_empty() {
        return 0;
    }
    if t.eq_ignore_ascii_case("true") || t.eq_ignore_ascii_case("false") || t.starts_with('#') {
        return LOOKS;
    }
    if t.len() > 80 {
        return 0;
    }
    if !t.contains(char::is_numeric) {
        let small = t.to_lowercase();
        return if TRUTH.split_whitespace().any(|w| w == small) { LOOKS } else { 0 };
    }
    let small = t.to_lowercase();
    // Other scripts write words together ("5مارس", "الربيع"); there a part of a word is enough. In Latin letters it has to be a whole word: "Main 5" is no month.
    if ELSEWHERE.split_whitespace().any(|m| m.chars().any(|c| c > '\u{370}') && small.contains(m)) {
        return LOOKS;
    }
    // What stands between the digits: signs that belong to numbers, dates and amounts, and words.
    let light = |c: char| c.is_whitespace() || " .,:;/-+()'\u{A0}\u{2212}\u{202F}\u{66B}\u{66C}\u{60C}\u{2019}\u{200E}\u{200F}\u{61C}".contains(c);
    // Signs of money, percent, and the signs for year, month, day and hour in Chinese, Japanese and Korean.
    let strong = |c: char| {
        matches!(
            c,
            '\u{20A0}'
                ..='\u{20CF}'
                    | '$'
                    | '%'
                    | '\u{66A}'
                    | '\u{FF05}'
                    | '\u{FF04}'
                    | '¢'
                    | '£'
                    | '¤'
                    | '¥'
                    | '\u{58F}'
                    | '\u{60B}'
                    | '\u{E3F}'
                    | '\u{FDFC}'
                    | '\u{17DB}'
                    | '年'
                    | '月'
                    | '日'
                    | '時'
                    | '时'
                    | '分'
                    | '秒'
                    | '元'
                    | '円'
                    | '년'
                    | '월'
                    | '일'
                    | '원'
        )
    };
    let mut words: Vec<&str> =
        small.split(|c: char| c.is_numeric() || strong(c) || (light(c) && c != '.' && c != '/')).map(|w| w.trim_matches(|c| c == '/')).filter(|w| w.contains(char::is_alphabetic)).collect();
    let sign = small.contains(strong);
    // A sign that no number has: a code, a name, a sentence.
    if small.chars().any(|c| !c.is_numeric() && !c.is_alphabetic() && !light(c) && !strong(c) && c != '\'') {
        return if sign { TAGGED } else { 0 };
    }
    let known = |w: &&str| {
        let w = w.trim_start_matches('.');
        let bare = w.trim_end_matches('.');
        let month = MONTHS.iter().any(|m| *m == bare || (bare.len() >= 3 && bare.len() <= 4 && bare.is_ascii() && m.starts_with(bare)));
        month || matches!(bare, "a" | "p" | "am" | "pm" | "e") || BESIDE.split_whitespace().chain(ELSEWHERE.split_whitespace()).any(|b| b == w || b == bare)
    };
    if matches!(words[..], ["a" | "p" | "e", ..]) && !small.starts_with(char::is_numeric) {
        // "p 5", "E10": the mark of the day stands behind the number
        return TAGGED;
    }
    words.retain(|w| !known(w));
    match words.len() {
        0 => LOOKS,
        1 => TAGGED,
        _ => 0,
    }
}
/// The number of the plain spelling of a text that can be written in another way: without vowel signs, every alef the same, wide letters narrow.
/// `None`: this is the plain spelling already.
pub fn folded(t: &str) -> Option<(u64, bool)> {
    if t.is_ascii() && !t.as_bytes().windows(2).any(|w| w.eq_ignore_ascii_case(b"ss")) {
        return None;
    }
    let mut o = String::with_capacity(t.len());
    for c in t.chars().flat_map(usual).flatten().flat_map(char::to_lowercase) {
        match c {
            '\u{FDF2}' => o.push_str("الله"),
            'أ' | 'إ' | 'آ' | 'ٱ' => o.push('ا'),
            'ؤ' => o.push('و'),
            'ئ' | 'ى' | '\u{6CC}' => o.push('ي'),
            '\u{6A9}' => o.push('ك'),
            'ة' => o.push('ه'),
            'ء' | '\u{640}' | '\u{64B}'..='\u{65F}' | '\u{670}' | '\u{300}'..='\u{36F}' => {}
            '\u{A0}' | '\u{202F}' => o.push(' '),
            '\u{2010}'..='\u{2015}' | '\u{2212}' => o.push('-'),
            '\u{2018}' | '\u{2019}' => o.push('\''),
            'ß' => o.push_str("ss"),
            'ﬁ' => o.push_str("fi"),
            'ﬂ' => o.push_str("fl"),
            'æ' => o.push_str("ae"),
            'œ' => o.push_str("oe"),
            'à'..='å' => o.push('a'),
            'ç' => o.push('c'),
            'è'..='ë' => o.push('e'),
            'ì'..='ï' | 'ı' => o.push('i'),
            'ñ' => o.push('n'),
            'ò'..='ö' => o.push('o'),
            'ù'..='ü' => o.push('u'),
            'ý' | 'ÿ' => o.push('y'),
            '\u{FF01}'..='\u{FF5E}' => o.extend(char::from_u32(c as u32 - 0xFEE0).into_iter().flat_map(char::to_lowercase)),
            '\u{660}'..='\u{669}' => o.push((b'0' + (c as u32 - 0x660) as u8) as char),
            '\u{6F0}'..='\u{6F9}' => o.push((b'0' + (c as u32 - 0x6F0) as u8) as char),
            c => o.push(c),
        }
    }
    let (own, plain) = (text(t).1, text(&o).1);
    (own != plain).then_some((plain, o.is_ascii()))
}
/// The number of a text, and of its plain spelling.
pub fn spelling(t: &str) -> (u64, u64) {
    let own = text(t).1;
    (own, folded(t).map_or(own, |f| f.0))
}
/// Can this text be written in another way at all? Then the formula has to remember it.
pub fn has_twins(t: &str) -> bool {
    folded(t).is_some() || !t.is_ascii()
}
/// A text that stands in a formula: would a condition take it for exactly this text and nothing else?
/// `Some(true)`: yes, but digits stand beside a word.
pub fn harmless(t: &str) -> Option<bool> {
    let k = text(t).0;
    (k & !TAGGED == TEXT).then_some(k & TAGGED != 0)
}
/// Kind, signs and number of a text. Capital and small letters are the same, as in a search of the program.
fn text(t: &str) -> (u16, u64) {
    if t.is_empty() {
        return (VOID, 0);
    }
    let mut k = TEXT;
    let (mut n, mut h) = (0u32, 0xCBF2_9CE4_8422_2325u64);
    for c in t.chars() {
        n += c.len_utf16() as u32;
        match c {
            '*' | '?' | '~' => k |= WILD,
            '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}' | '\u{0640}' | '\u{061C}' | '\u{AD}' | '\u{300}'..='\u{36F}' => k |= ODD,
            _ => {}
        }
        for l in c.to_lowercase() {
            h = (h.rotate_left(7) ^ l as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            h ^= h >> 29;
        }
    }
    if t.starts_with(['<', '>', '=']) {
        k |= SIGN;
    }
    if n > 255 {
        k |= LONG;
    }
    (k | looks(t), h)
}

/// Goes through all shared texts and keeps for each only its number and its signs.
struct Shared {
    out: Vec<(u64, u16)>,
    folds: Folds,
    /// Only one bit for each text: does it hold `*`, `?` or `~`?
    bits: Option<Vec<u64>>,
    n: usize,
    raw: Vec<u8>,
    inside: bool,
    aid: bool,
}
impl Reader for Shared {
    fn tag(&mut self, t: Tag) -> Result<crate::inflate::Flow, Problem> {
        match (t.name, t.open) {
            (b"si", true) => self.raw.clear(),
            (b"t", true) => self.inside = !t.close && !self.aid,
            (b"t", false) => self.inside = false,
            // The reading aid for Japanese is not part of the text.
            (b"rPh", o) => self.aid = o && !t.close,
            _ => {}
        }
        if t.name == b"si" && t.close {
            if let Some(b) = &mut self.bits {
                if self.n % 64 == 0 {
                    b.push(0);
                }
                b[self.n / 64] |= (self.raw.iter().any(|c| matches!(c, b'*' | b'?' | b'~')) as u64) << (self.n % 64);
            } else {
                let t = String::from_utf8_lossy(&self.raw);
                let (k, h) = text(&t);
                if let Some(f) = folded(&t) {
                    self.folds.insert(h, f);
                }
                self.out.push((h, k));
            }
            self.n += 1;
        }
        Ok(crate::inflate::Flow::Used(0))
    }
    fn text(&mut self, raw: &[u8], verbatim: bool) {
        if self.inside {
            if verbatim {
                self.raw.extend_from_slice(raw);
            } else {
                plain(raw, &mut self.raw);
            }
        }
    }
}

/// Before anything else: which of the shared texts could be a pattern when somebody searches with them.
pub fn patterns(src: &mut dyn Source, zip: &Zip, book: &Book, meter: &mut Meter) -> Result<Vec<u64>, Problem> {
    let Some(p) = book.texts else { return Ok(Vec::new()) };
    let mut s = Shared { out: Vec::new(), folds: Folds::new(), bits: Some(Vec::new()), n: 0, raw: Vec::new(), inside: false, aid: false };
    let place = zip.place(src, p)?;
    unpack(src, place, &mut Walk::new(&mut s), meter)?;
    Ok(s.bits.unwrap_or_default())
}

pub fn read(src: &mut dyn Source, zip: &Zip, book: &Book, wishes: &Wishes, meter: &mut Meter) -> Result<Values, Problem> {
    let mut out = BTreeMap::new();
    let mut texts: Vec<(u64, u16)> = Vec::new();
    let mut folds = Folds::new();
    let mut sheets: Vec<u16> = wishes.0.keys().map(|k| k.0).collect();
    sheets.dedup();
    let part = |s: &u16| book.sheets.get(*s as usize).and_then(|s| s.part);
    *meter = Meter::stage(0.8, 1.0, sheets.iter().filter_map(part).chain(book.texts).map(|p| zip.parts[p].packed).sum());
    if let Some(p) = book.texts.filter(|_| !wishes.0.is_empty()) {
        let mut s = Shared { out: Vec::new(), folds: Folds::new(), bits: None, n: 0, raw: Vec::new(), inside: false, aid: false };
        let place = zip.place(src, p)?;
        unpack(src, place, &mut Walk::new(&mut s), meter)?;
        (texts, folds) = (s.out, s.folds);
    }
    for sheet in sheets {
        let Some(p) = part(&sheet) else { continue };
        let mut t = Taker { strips: Vec::new(), texts: &texts, folds: core::mem::take(&mut folds) };
        for ((_, col), (r0, r1)) in wishes.0.range((sheet, 0)..=(sheet, u32::MAX)) {
            t.strips.resize_with(*col as usize + 1, || None);
            let n = (r1 - r0 + 1) as usize;
            t.strips[*col as usize] = Some(Strip { r0: *r0, kinds: vec![EMPTY; n], values: vec![0; n] });
        }
        let place = zip.place(src, p)?;
        sheet::look(src, place, meter, &mut t)?;
        folds = core::mem::take(&mut t.folds);
        out.extend(t.strips.into_iter().enumerate().filter_map(|(c, s)| Some(((sheet, c as u32), s?))));
    }
    Ok(Values(out, folds))
}

/// What is known about the values in one piece of a column.
#[derive(Default, Debug, Clone)]
pub struct Facts {
    /// Number of cells and the first row for each kind: empty, number, text, yes or no, error, not seen, text without a letter.
    pub kinds: [(u32, u32); 7],
    /// The same for the signs: PART (numbers); LOOKS, WILD, SIGN, ODD, LONG, TAGGED (texts).
    pub part: (u32, u32),
    /// The number 0. An empty cell is equal to it in `A=x`, but not in a condition.
    pub zero: (u32, u32),
    pub signs: [(u32, u32); 6],
    /// Only numbers, and each at least as large as the one before. The first row that is not.
    pub falls: Option<u32>,
    /// The first row whose value stood there before.
    pub double: Option<u32>,
}

impl Values {
    pub fn get(&self, sheet: u16, col: u32, row: u32) -> Option<(u16, u64)> {
        Some(self.0.get(&(sheet, col))?.get(row))
    }
    /// `twice`: also look for values that stand there twice. That needs a sorted copy.
    pub fn facts(&self, sheet: u16, col: u32, r0: u32, r1: u32, twice: bool) -> Option<Facts> {
        let s = self.0.get(&(sheet, col))?;
        let mut f = Facts::default();
        let add = |x: &mut (u32, u32), r: u32| {
            if x.0 == 0 {
                x.1 = r;
            }
            x.0 += 1;
        };
        let mut before = f64::NEG_INFINITY;
        let mut seen: Vec<(u64, u32)> = Vec::new();
        for r in r0..=r1 {
            let (k, v) = s.get(r);
            add(&mut f.kinds[(k & KIND) as usize], r);
            match k & KIND {
                NUMBER => {
                    if k & PART != 0 {
                        add(&mut f.part, r);
                    }
                    let x = f64::from_bits(v);
                    if x == 0.0 {
                        add(&mut f.zero, r);
                    }
                    if x < before && f.falls.is_none() {
                        f.falls = Some(r);
                    }
                    before = x;
                }
                TEXT => {
                    for (i, sign) in [LOOKS, WILD, SIGN, ODD, LONG, TAGGED].into_iter().enumerate() {
                        if k & sign != 0 {
                            add(&mut f.signs[i], r);
                        }
                    }
                }
                _ => {}
            }
            if k & KIND != NUMBER && f.falls.is_none() {
                f.falls = Some(r);
            }
            if twice && matches!(k & KIND, NUMBER | TEXT | YES_NO) {
                seen.push((key(k, v), r));
            }
        }
        seen.sort_unstable();
        f.double = seen.windows(2).filter(|w| w[0].0 == w[1].0).map(|w| w[1].1).min();
        Some(f)
    }
    /// The first cell of the list that is another spelling of a key: "أحمد" and "احمد". Keys: a piece of a column, or a text of the formula.
    pub fn twin(&self, list: (u16, u32, u32, u32), keys: Option<(u16, u32, u32, u32)>, word: (u64, u64)) -> Option<u32> {
        if self.1.is_empty() && word.0 == word.1 {
            return None;
        }
        let plain = |h: u64| self.1.get(&h).map_or(h, |f| f.0);
        let mut wanted: BTreeMap<u64, u64> = BTreeMap::new();
        // Two keys with different spellings: then every cell of the list with one of them is another spelling of the other.
        let mut both: Vec<u64> = Vec::new();
        let mut want = |f: u64, h: u64| {
            if *wanted.entry(f).or_insert(h) != h {
                both.push(f);
            }
        };
        match keys {
            Some((s, c, r0, r1)) => {
                let s = self.0.get(&(s, c))?;
                (r0..=r1).map(|r| s.get(r)).filter(|x| x.0 & KIND == TEXT).for_each(|x| want(plain(x.1), x.1));
            }
            None => want(word.1, word.0),
        }
        let s = self.0.get(&(list.0, list.1))?;
        // The formula did not keep a text of plain letters. So any cell that is another spelling of such a text can be its twin.
        let any = keys.is_none() && word == (0, 0);
        (list.2..=list.3).find(|r| {
            let x = s.get(*r);
            if any {
                return x.0 & KIND == TEXT && self.1.get(&x.1).is_some_and(|f| f.1);
            }
            x.0 & KIND == TEXT && (wanted.get(&plain(x.1)).is_some_and(|h| *h != x.1) || both.contains(&plain(x.1)))
        })
    }
    /// For each value of a list its first row.
    pub fn places(&self, sheet: u16, col: u32, r0: u32, r1: u32) -> Option<Vec<(u64, u32)>> {
        let s = self.0.get(&(sheet, col))?;
        let mut v: Vec<(u64, u32)> = (r0..=r1).map(|r| (s.get(r), r)).filter(|((k, _), _)| matches!(k & KIND, NUMBER | TEXT | YES_NO)).map(|((k, v), r)| (key(k, v), r)).collect();
        v.sort_unstable();
        v.dedup_by_key(|x| x.0);
        Some(v)
    }
}
/// A number, a text and a truth value are never equal.
fn key(k: u16, v: u64) -> u64 {
    (v ^ (k & KIND) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}
/// Cells that are read until the value is found: at least and at most. `all`: the number of cells in the list.
pub fn until(places: &[(u64, u32)], r0: u32, all: f64, cell: Option<(u16, u64)>) -> (f64, f64) {
    match cell {
        Some((k, v)) if matches!(k & KIND, NUMBER | YES_NO) || (k & KIND == TEXT && k & WILD == 0) => match places.binary_search_by_key(&key(k, v), |x| x.0) {
            Ok(i) => ((places[i].1 - r0 + 1) as f64, (places[i].1 - r0 + 1) as f64),
            Err(_) => (all, all),
        },
        // Patterns, empty cells and errors: the program goes its own way there.
        _ => (0.0, all),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signs() {
        for t in [
            "5 مارس",
            "٥ رمضان",
            "3 März",
            "12 ر.س",
            "003",
            "3",
            "1E5",
            "12.5%",
            "1/2",
            "5 pm",
            "Mar 5",
            "march1",
            "SEPT2",
            "TRUE",
            "false",
            "#N/A",
            "٣",
            "$ 1,200",
            "2026-12-25",
            "12:30",
            "VRAI",
            "Wahr",
            "ИСТИНА",
            "doğru",
        ] {
            assert!(text(t).0 & LOOKS != 0, "{t}");
        }
        for t in ["P-0042", "A12", "Shop 07", "x", "E10", "متجر 07", "May I", "March", "3rd", "1 Janet", "p 5"] {
            assert!(text(t).0 & LOOKS == 0, "{t}");
        }
        assert_eq!(text("Straße 5").1, text("STRASSE 5").1 ^ text("STRASSE 5").1 ^ text("straße 5").1);
        assert!(text("a*").0 & WILD != 0 && text(">5").0 & SIGN != 0 && text("a\u{200F}").0 & ODD != 0 && text("محـمد").0 & ODD != 0);
        assert_eq!(text("").0, VOID);
        // Region formats of the Gulf, Egypt and others: amounts, times and percents that a condition there reads as numbers
        for t in [
            "SAR 5",
            "5 SAR",
            "\u{20C1} 5",
            "\u{20C1}5",
            "AED 5",
            "EGP 5",
            "5 ريال",
            "٥ ريال",
            "5:30 م",
            "٥:٣٠ ص",
            "٥٪",
            "٣٫٥",
            "١٬٠٠٠",
            "5 kr.",
            "CHF 5",
            "5₹",
            "2026年1月5日",
            "5월 3일",
            "R$ 5",
            "5 zł",
            "5 maart",
            "5 a.m.",
            "Rs. 5",
        ] {
            assert!(text(t).0 & LOOKS != 0, "{t}");
        }
        for t in ["Shop 07", "متجر 07", "A12", "7B", "P-0042", "3rd"] {
            assert!(text(t).0 & TAGGED != 0 && harmless(t) == Some(true), "{t}");
        }
        for t in ["Shop 07 north", "co-op", "May I", "a&b 5"] {
            assert!(harmless(t) == Some(false), "{t}");
        }
        assert!(harmless("SAR 5").is_none());
        for (a, b) in [
            ("أحمد", "احمد"),
            ("محمّد", "محمد"),
            ("مدرسة", "مدرسه"),
            ("Straße", "STRASSE"),
            ("Ｓhop", "shop"),
            ("a\u{A0}b", "a b"),
            ("Café", "cafe"),
            ("على", "علي"),
            ("ﻣﺤﻤﺪ", "محمد"),
            ("ﺷﺮﻛﺔ ﷲ", "شركة الله"),
            ("ﻻ", "لا"),
        ] {
            let (a, b) = (spelling(a), spelling(b));
            assert!(a.0 != b.0 && a.1 == b.1);
        }
        assert!(spelling("سارة").1 != spelling("سمير").1 && folded("Shop 07").is_none());
    }
}
