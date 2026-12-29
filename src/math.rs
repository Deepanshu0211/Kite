//! Small, bounded expression parser. No code evaluation or external processes.
pub fn evaluate(input: &str) -> Option<String> {
    let s = input.trim().trim_start_matches('=').trim();
    if s.len() > 512 || !s.contains(['+', '-', '*', '/', '^', '(', '%', '×', '÷']) && s != "pi" {
        return None;
    }
    let normalized = s.replace('×', "*").replace('÷', "/");
    let mut p = Parser(normalized.as_bytes());
    let value = p.expr(0, 0)?;
    if p.peek().is_some() || !value.is_finite() {
        return None;
    }
    let text = if value == 0.0 {
        "0".to_owned()
    } else if value.abs() >= 1e15 || value.abs() < 1e-9 {
        format!("{value:e}")
    } else {
        let digits = (14 - value.abs().log10().floor() as i32).clamp(0, 16) as usize;
        let result = format!("{value:.digits$}");
        if digits == 0 {
            result
        } else {
            result.trim_end_matches('0').trim_end_matches('.').into()
        }
    };
    Some(text)
}

struct Parser<'a>(&'a [u8]);

impl Parser<'_> {
    fn peek(&mut self) -> Option<u8> {
        self.0 = self.0.trim_ascii_start();
        self.0.first().copied()
    }
    fn eat(&mut self, ch: u8) -> bool {
        if self.peek() == Some(ch) {
            self.0 = &self.0[1..];
            true
        } else {
            false
        }
    }
    fn expr(&mut self, min: u8, depth: u8) -> Option<f64> {
        if depth >= 48 {
            return None;
        }
        let mut lhs = match self.peek()? {
            b'+' | b'-' => {
                let negative = self.0[0] == b'-';
                self.0 = &self.0[1..];
                let n = self.expr(5, depth + 1)?;
                if negative { -n } else { n }
            }
            b'(' => {
                self.0 = &self.0[1..];
                let n = self.expr(0, depth + 1)?;
                self.eat(b')').then_some(n)?
            }
            b'a'..=b'z' => {
                let end = self
                    .0
                    .iter()
                    .take_while(|b| b.is_ascii_alphabetic())
                    .count();
                let name = &self.0[..end];
                self.0 = &self.0[end..];
                if name == b"pi" {
                    std::f64::consts::PI
                } else {
                    if !self.eat(b'(') {
                        return None;
                    }
                    let n = self.expr(0, depth + 1)?;
                    if !self.eat(b')') {
                        return None;
                    }
                    match name {
                        b"sqrt" => n.sqrt(),
                        b"abs" => n.abs(),
                        b"round" => n.round(),
                        b"sin" => n.sin(),
                        b"cos" => n.cos(),
                        b"ln" => n.ln(),
                        _ => return None,
                    }
                }
            }
            _ => {
                let end = self
                    .0
                    .iter()
                    .take_while(|&&b| b.is_ascii_digit() || b == b'.')
                    .count();
                let n = std::str::from_utf8(&self.0[..end]).ok()?.parse().ok()?;
                self.0 = &self.0[end..];
                n
            }
        };
        loop {
            if self.eat(b'%') {
                lhs /= 100.0;
                continue;
            }
            let Some(op) = self.peek() else { break };
            let (l, r) = match op {
                b'+' | b'-' => (1, 2),
                b'*' | b'/' => (3, 4),
                b'^' => (6, 5),
                _ => break,
            };
            if l < min {
                break;
            }
            self.0 = &self.0[1..];
            let rhs = self.expr(r, depth + 1)?;
            lhs = match op {
                b'+' => lhs + rhs,
                b'-' => lhs - rhs,
                b'*' => lhs * rhs,
                b'/' => lhs / rhs,
                b'^' => lhs.powf(rhs),
                _ => unreachable!(),
            };
            if !lhs.is_finite() {
                return None;
            }
        }
        lhs.is_finite().then_some(lhs)
    }
}

#[test]
fn expressions() {
    for (expression, expected) in [
        ("2+3*4", "14"),
        ("(8-2)/4", "1.5"),
        ("= 2^3^2", "512"),
        ("sqrt(81) + 5 × 2", "19"),
        ("-2^2", "-4"),
        ("200 * 15%", "30"),
        ("0.1 + 0.2", "0.3"),
        ("5÷2", "2.5"),
        ("2^-2", "0.25"),
    ] {
        assert_eq!(evaluate(expression).as_deref(), Some(expected));
    }
    for bad in [
        "1/0",
        "notepad",
        "42",
        "1+",
        "sqrt(-1)",
        "2**3",
        "5+2x",
        "999/0^2",
        &"(".repeat(99),
    ] {
        assert!(evaluate(bad).is_none());
    }
}
