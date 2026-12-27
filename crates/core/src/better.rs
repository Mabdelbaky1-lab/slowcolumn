//! What to write instead. Only forms are offered for which it is known when they give another result, and only when all of that was looked up in this
//! file and holds. Everything else stays without a formula: a reason without advice is better than wrong advice.

use crate::answer::ColumnAnswer;
use crate::book::Book;
use crate::count::block;
use crate::formula::{column_name, copied, parse, Area, Formula, Node, Shape, Where, N};
use crate::groups::{Groups, How};
use alloc::{format, string::String, vec, vec::Vec};

pub struct Better {
    pub kind: &'static str,
    /// The proof workbooks agreed in the real program.
    pub proven: bool,
    /// The conditions on which "the same result" rests: all of them have to hold in the file.
    pub needs: Vec<&'static str>,
    /// One text for the first cell, to be filled down (and to the right) to the last one. Empty when a condition does not hold or is not known.
    pub cell: String,
    pub to: String,
    pub formula: String,
}

struct Text<'a> {
    f: &'a Formula,
    text: &'a [u8],
}
impl Text<'_> {
    fn of(&self, n: N) -> String {
        let (a, b) = self.f.spans[n as usize];
        String::from_utf8_lossy(&self.text[a as usize..b as usize]).trim().into()
    }
    fn args(&self, first: u32, count: u32) -> &[N] {
        &self.f.list[first as usize..(first + count) as usize]
    }
    /// The function and its arguments, when this is a call of a built-in function.
    fn call(&self, n: N) -> Option<(String, &[N])> {
        match self.f.nodes[n as usize] {
            Node::Call(w, first, count, Where::Here) => {
                let name = String::from_utf8_lossy(&self.f.words[w as usize]).to_uppercase();
                Some((name.strip_prefix("_XLFN.").unwrap_or(&name).into(), self.args(first, count)))
            }
            _ => None,
        }
    }
    fn area(&self, n: N) -> Option<Area> {
        match self.f.nodes[n as usize] {
            Node::Area(a) if matches!(a.on, Where::Here | Where::Sheet(_)) => Some(a),
            _ => None,
        }
    }
}

pub fn find(c: &ColumnAnswer, book: &Book, groups: &Groups) -> Option<Better> {
    let g = &groups.all[c.group as usize];
    let (col, row) = (c.col, c.first);
    let text = copied(groups.text(c.group), (g.col as u32, g.row), (col, row))?;
    let mut f = Formula::default();
    let root = parse(&text, col as i32, row as i32, book, &mut f).ok()?;
    let t = Text { f: &f, text: &text };
    let (kind, needs, formula) = match g.how {
        How::Plain => running_total(&t, root, c).or_else(|| twice(&t, root, c)).or_else(|| conditional(&t, root, c))?,
        How::Array => conditional(&t, root, c)?,
        _ => return None,
    };
    // K10 is known for every column, also when nothing had to be looked up for it.
    let same = c.different == 1 && c.formulas == (c.last - c.first + 1) as u64 * (c.to - c.col + 1) as u64;
    let holds = |k: &str| if k == "K10" { same } else { c.checks.iter().any(|x| x.id == k && x.holds == Some(true)) };
    let good = needs.iter().all(|k| holds(k));
    let cell = format!("{}{}", column_name(col), row);
    let to = format!("{}{}", column_name(c.to), c.last);
    let proven = crate::table::proven(kind);
    Some(if good { Better { kind, proven, needs, cell, to, formula } } else { Better { kind, proven, needs, cell: String::new(), to: String::new(), formula: String::new() } })
}

type Found = Option<(&'static str, Vec<&'static str>, String)>;

/// `SUM($F$2:F2)`, filled down from row 2: the cell above and one number more.
/// The form with OFFSET stays right when rows are inserted, but it is calculated after every change, together with everything that reads this column.
/// Where that could be felt (K20) there is only the plain form, and the page has to say what goes wrong with it after a row is inserted.
fn running_total(t: &Text, root: N, c: &ColumnAnswer) -> Found {
    let (name, args) = t.call(root)?;
    let a = t.area(*args.first()?)?;
    let b = block(&a, c.col, c.first);
    let column = b.c0 == b.c1 && !(c.col..=c.to).contains(&b.c0);
    // The area begins in the row of the first formula and ends in the own row. Otherwise the cell above holds another sum.
    if name != "SUM" || args.len() != 1 || a.on != Where::Here || a.shape != Shape::Area || !column || !a.a.r_fix || a.b.r_fix || a.b.r != 0 || b.r0 != c.first || c.first < 2 || c.last == c.first {
        return None;
    }
    let area = t.of(args[0]);
    let own = area.rsplit_once(':')?.1.trim();
    if c.checks.iter().any(|x| x.id == "K20" && x.holds == Some(true)) {
        return Some(("running_total", vec!["K10", "K11", "K12", "K13", "K20"], format!("=SUM(OFFSET({}{},-1,0),{own})", column_name(c.col), c.first)));
    }
    Some(("running_total_simple", vec!["K10", "K11", "K12", "K13"], format!("=SUM({}{},{own})", column_name(c.col), c.first - 1)))
}

/// `IF(ISNA(x),other,x)`: the same work twice.
fn twice(t: &Text, root: N, c: &ColumnAnswer) -> Found {
    let (name, args) = t.call(root)?;
    if name != "IF" || args.len() != 3 || c.volatile > 0 || c.perhaps_volatile > 0 {
        return None;
    }
    let (ask, inside) = t.call(args[0])?;
    let new = match ask.as_str() {
        "ISNA" => ("asked_twice_na", "IFNA"),
        "ISERROR" => ("asked_twice_error", "IFERROR"),
        _ => return None,
    };
    let (x, y) = (t.of(*inside.first()?), t.of(args[2]));
    // Letter for letter the same, and a call: a plain reference costs nothing twice.
    if inside.len() != 1 || x != y || t.call(args[2]).is_none() || !never_empty(t, args[1]) {
        return None;
    }
    // These hand over a cell and not only its value, and it can be empty. The proof workbooks ask that for IFERROR (line 57), for IFNA only around a VLOOKUP.
    if new.1 == "IFNA" && t.call(args[2]).is_some_and(|c| ["INDEX", "OFFSET", "INDIRECT", "CHOOSE", "IF", "IFS", "SWITCH", "XLOOKUP"].contains(&c.0.as_str())) {
        return None;
    }
    Some((new.0, vec!["K10"], format!("={}({x},{})", new.1, t.of(args[1]))))
}

/// Something that surely has a value. An empty cell is shown as 0 by `IF`, but Microsoft's page about IFERROR says that it is taken as an empty text there.
/// So a cell, and every function that can hand over a cell (INDEX, VLOOKUP, IF ...), is not enough.
fn never_empty(t: &Text, n: N) -> bool {
    const VALUES: [&str; 31] = [
        "NA",
        "TODAY",
        "DATE",
        "TEXT",
        "CONCATENATE",
        "CONCAT",
        "TEXTJOIN",
        "TRIM",
        "UPPER",
        "LOWER",
        "PROPER",
        "LEFT",
        "RIGHT",
        "MID",
        "LEN",
        "ROUND",
        "ROUNDUP",
        "ROUNDDOWN",
        "INT",
        "ABS",
        "SUM",
        "AVERAGE",
        "COUNT",
        "COUNTA",
        "COUNTIF",
        "COUNTIFS",
        "SUMIF",
        "SUMIFS",
        "SUMPRODUCT",
        "ROW",
        "COLUMN",
    ];
    match t.f.nodes[n as usize] {
        Node::Num(_) | Node::Text(_) | Node::Bool(_) => true,
        Node::One(_, x) => matches!(t.f.nodes[x as usize], Node::Num(_)) || t.area(x).is_some_and(|a| a.shape == Shape::Cell),
        Node::Two(..) => true,
        Node::Call(..) => t.call(n).is_some_and(|(name, _)| VALUES.contains(&name.as_str())),
        _ => false,
    }
}

/// `TODAY()-30`, `DATE(2026,1,31)`: a day. Never 0 and never with a part of a day, which could be rounded on the way into the text of a condition.
fn whole_day(t: &Text, n: N) -> bool {
    let whole = |n: N| matches!(t.f.nodes[n as usize], Node::Num(v) if v.abs() < 1e6 && v as i64 as f64 == v);
    match t.f.nodes[n as usize] {
        Node::Two(b'+' | b'-', x, y) => whole_day(t, x) && whole(y),
        Node::Call(..) => t.call(n).is_some_and(|(name, args)| name == "TODAY" && args.is_empty() || name == "DATE" && args.len() == 3 && args.iter().all(|a| whole(*a))),
        _ => false,
    }
}

/// `SUMPRODUCT((A=x)*(B>y)*F)` and its relatives: a sum or a number of rows with conditions.
fn conditional(t: &Text, root: N, c: &ColumnAnswer) -> Found {
    let (name, args) = t.call(root)?;
    if name != "SUMPRODUCT" || args.is_empty() {
        return None;
    }
    let mut pairs: Vec<String> = Vec::new();
    let mut amount: Option<(N, bool)> = None;
    let (mut order, mut rows) = (false, None);
    let mut size = |a: &Area| {
        let b = block(a, c.col, c.first);
        let n = b.r1 - b.r0;
        // One column each, all equally long, and more than one cell.
        let ok = b.c0 == b.c1 && n > 0 && a.a.r_fix == a.b.r_fix && *rows.get_or_insert(n) == n;
        ok.then_some(())
    };
    for &arg in args {
        let mut parts: Vec<N> = Vec::new();
        let mut open = vec![arg];
        while let Some(n) = open.pop() {
            match t.f.nodes[n as usize] {
                Node::Two(b'*', x, y) => open.extend([y, x]),
                _ => parts.push(n),
            }
        }
        let calculated = parts.len() > 1;
        for n in parts {
            // `--(A=x)` makes numbers out of TRUE and FALSE, just as a multiplication does.
            let (mut n, mut numbers) = (n, calculated);
            if let Node::One(b'-', x) = t.f.nodes[n as usize] {
                let Node::One(b'-', y) = t.f.nodes[x as usize] else { return None };
                (n, numbers) = (y, true);
            }
            match t.f.nodes[n as usize] {
                Node::Num(1.0) if calculated => {}
                Node::Two(op @ (b'=' | b'<' | b'>' | b'l' | b'g'), x, y) if numbers => {
                    let list = |n: N| t.area(n).filter(|a| a.shape != Shape::Cell);
                    let (area, key, op) = match (list(x), list(y)) {
                        (Some(a), None) => (a, y, op),
                        (None, Some(a)) => (
                            a,
                            x,
                            match op {
                                b'<' => b'>',
                                b'>' => b'<',
                                b'l' => b'g',
                                b'g' => b'l',
                                o => o,
                            },
                        ),
                        _ => return None,
                    };
                    let list = if t.area(x).is_some_and(|a| a == area) { x } else { y };
                    size(&area)?;
                    // The key: one cell, a number or a text in the formula, or something that is surely a number. Everything else could be a list or anything.
                    let single = match t.f.nodes[key as usize] {
                        Node::Area(_) => t.area(key).is_some_and(|a| a.shape == Shape::Cell),
                        // An empty cell is equal to 0 in a product, but not in a condition.
                        Node::Num(v) => v != 0.0 || op != b'=',
                        Node::Text(_) => op == b'=',
                        _ => whole_day(t, key),
                    };
                    if !single {
                        return None;
                    }
                    let sign = match op {
                        b'<' => "<",
                        b'>' => ">",
                        b'l' => "<=",
                        b'g' => ">=",
                        _ => "",
                    };
                    order |= !sign.is_empty();
                    pairs.push(format!("{},{}{}", t.of(list), if sign.is_empty() { String::new() } else { format!("\"{sign}\"&") }, t.of(key)));
                }
                Node::Area(_) if amount.is_none() => {
                    size(&t.area(n)?)?;
                    amount = Some((n, calculated || numbers));
                }
                _ => return None,
            }
        }
    }
    if pairs.is_empty() {
        return None;
    }
    let mut needs = vec!["K2", "K3", "K4", "K5", "K6", "K10", "K14", "K15", "K16", "K19", "K21"];
    if order {
        needs.push("K17");
    }
    let formula = match amount {
        Some((n, calculated)) => {
            if calculated {
                needs.extend(["K1", "K7", "K18"]);
            }
            format!("=SUMIFS({},{})", t.of(n), pairs.join(","))
        }
        None => format!("=COUNTIFS({})", pairs.join(",")),
    };
    needs.sort_by_key(|k| k[1..].parse::<u32>().unwrap_or(0));
    Some((if amount.is_some() { "conditional_sum" } else { "conditional_count" }, needs, formula))
}
