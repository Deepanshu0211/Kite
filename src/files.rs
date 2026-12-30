//! The existing Windows Search index is the only global file index. This module
//! runs on an apartment-initialized worker, never in the message loop.
use crate::{
    exclusions::Exclusions,
    search::{Item, Kind},
};
use std::{
    collections::HashSet,
    path::{Component, Path, Prefix},
};
use windows::{
    Win32::System::{Com::*, Ole::DISPID_PROPERTYPUT, Variant::VARIANT},
    core::{BSTR, GUID, PCWSTR, Result as WinResult, w},
};

struct Dispatch(IDispatch);
impl Dispatch {
    // ADO is installed with Windows. Late binding keeps COM lifetime and all
    // VARIANT ownership local to the worker. Arguments are in COM order.
    fn invoke(
        &self,
        name: PCWSTR,
        flags: DISPATCH_FLAGS,
        args: &mut [VARIANT],
    ) -> WinResult<VARIANT> {
        let mut result = VARIANT::default();
        let mut id = 0;
        let mut put = DISPID_PROPERTYPUT;
        let params = DISPPARAMS {
            rgdispidNamedArgs: &mut put,
            cNamedArgs: u32::from(flags == DISPATCH_PROPERTYPUT),
            rgvarg: args.as_mut_ptr(),
            cArgs: args.len() as u32,
        };
        unsafe {
            self.0
                .GetIDsOfNames(&GUID::zeroed(), &name, 1, 0x400, &mut id)?;
            self.0.Invoke(
                id,
                &GUID::zeroed(),
                0x400,
                flags,
                &params,
                Some(&mut result),
                None,
                None,
            )?;
        }
        Ok(result)
    }
    fn method(&self, name: PCWSTR, args: &mut [VARIANT]) -> WinResult<VARIANT> {
        self.invoke(name, DISPATCH_METHOD, args)
    }
    fn get(&self, name: PCWSTR) -> WinResult<VARIANT> {
        self.invoke(name, DISPATCH_PROPERTYGET, &mut [])
    }
    fn field(&self, index: i32) -> WinResult<Dispatch> {
        let value = self.invoke(
            w!("Item"),
            DISPATCH_PROPERTYGET,
            &mut [VARIANT::from(index)],
        )?;
        Ok(Self(IDispatch::try_from(&value)?))
    }
}

pub struct Index(Dispatch);
impl Index {
    pub fn open() -> WinResult<Self> {
        let conn = unsafe {
            let clsid = CLSIDFromProgID(w!("ADODB.Connection"))?;
            Dispatch(CoCreateInstance(&clsid, None, CLSCTX_INPROC_SERVER)?)
        };
        conn.method(
            w!("Open"),
            &mut [VARIANT::from(
                "Provider=Search.CollatorDSO;Extended Properties='Application=Windows';",
            )],
        )?;
        Ok(Self(conn))
    }
    pub fn query(
        &self,
        q: &str,
        filters: &Exclusions,
        obsolete: impl Fn() -> bool,
    ) -> WinResult<Vec<Item>> {
        if obsolete() {
            return Ok(vec![]);
        }
        // Use the search engine's term index first. Fall back to literal
        // substring matching for punctuation and misses, e.g. "port" in "report".
        if let Some(prefix) = prefix_statement(q)
            && let Ok(rows) = self.collect(&prefix, q, filters, &obsolete)
            && (!rows.is_empty() || obsolete())
        {
            return Ok(rows);
        }
        if obsolete() {
            return Ok(vec![]);
        }
        let Some(sql) = statement(q) else {
            return Ok(vec![]);
        };
        self.collect(&sql, q, filters, &obsolete)
    }

    fn collect(
        &self,
        sql: &str,
        q: &str,
        filters: &Exclusions,
        obsolete: &impl Fn() -> bool,
    ) -> WinResult<Vec<Item>> {
        let result = self.0.method(w!("Execute"), &mut [VARIANT::from(sql)])?;
        let rs = Dispatch(IDispatch::try_from(&result)?);
        // ADO normally asks Windows Search for one row at a time. Allow one
        // provider fetch per bounded query, still consuming rows individually
        // so obsolete queries can be discarded. CacheSize is optional.
        let _ = rs.invoke(
            w!("CacheSize"),
            DISPATCH_PROPERTYPUT,
            &mut [VARIANT::from(128i32)],
        );
        let mut matches = vec![];
        if !obsolete() && !bool::try_from(&rs.get(w!("EOF"))?)? {
            let fields = Dispatch(IDispatch::try_from(&rs.get(w!("Fields"))?)?);
            let path = fields.field(0)?;
            let attributes = fields.field(1)?;
            let mut seen = HashSet::with_capacity(128);
            let lower = q.trim().to_lowercase();
            loop {
                if obsolete() {
                    return Ok(Vec::new());
                }
                if let Ok(bstr) = BSTR::try_from(&path.get(w!("Value"))?) {
                    let value = bstr.to_string();
                    let attr = u32::try_from(&attributes.get(w!("Value"))?).unwrap_or_default();
                    if let Some(row) = as_item(&value, attr, &lower, filters)
                        && seen.insert(value.to_lowercase())
                    {
                        matches.push(row);
                    }
                }
                rs.method(w!("MoveNext"), &mut [])?;
                if bool::try_from(&rs.get(w!("EOF"))?)? {
                    break;
                }
            }
            matches.sort_by_cached_key(|i| {
                let name = i.normalized_name();
                (name != lower, !name.starts_with(&lower), i.name.len())
            });
            matches.truncate(60);
        }
        let _ = rs.method(w!("Close"), &mut []);
        Ok(matches)
    }
}

const SELECT: &str = "SELECT TOP 128 System.ItemPathDisplay, System.FileAttributes FROM SystemIndex WHERE SCOPE='file:'";
fn prefix_statement(input: &str) -> Option<String> {
    let q = input.trim();
    if q.len() > 128 || q.chars().count() < 2 || !q.chars().all(char::is_alphanumeric) {
        return None;
    }
    Some(format!(
        "{SELECT} AND CONTAINS(System.FileName, '\"{q}*\"')"
    ))
}

fn statement(input: &str) -> Option<String> {
    let q = input.trim();
    if q.chars().count() < 2 || q.len() > 512 || !q.chars().any(char::is_alphanumeric) {
        return None;
    }
    // Convert wildcard metacharacters to broad candidates. Recheck literal
    // substrings below. No user input becomes a SQL operator or property.
    let term = q
        .replace('\'', "''")
        .replace(['%', '_', '[', ']', '*', '?', '\n', '\r', '\t'], "%");
    Some(format!("{SELECT} AND System.FileName LIKE '%{term}%'"))
}
fn as_item(value: &str, attr: u32, q: &str, filters: &Exclusions) -> Option<Item> {
    let path = Path::new(value);
    if !matches!(path.components().next(),Some(Component::Prefix(p)) if matches!(p.kind(),Prefix::Disk(_)))
        || !path.is_absolute()
        || attr & 6 != 0
        || filters.blocked_path(value)
    {
        return None;
    }
    let name = path.file_name()?.to_str()?;
    if !name.to_lowercase().contains(q) || name.starts_with("~$") {
        return None;
    }
    let kind = if attr & 16 != 0 {
        Kind::Folder
    } else {
        Kind::File
    };
    Some(Item::new(name, value, kind, ""))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn literals_and_boundaries() {
        assert!(
            prefix_statement("report")
                .unwrap()
                .ends_with("'\"report*\"')")
        );
        assert!(prefix_statement("today's plan").is_none());
        assert!(prefix_statement("a*b").is_none());
        assert!(statement("a").is_none() && statement("%%").is_none());
        assert!(statement("o'brien").unwrap().contains("o''brien"));
        let f = Exclusions::default();
        assert!(as_item(r"C:\files\ab.txt", 0, "a_", &f).is_none());
        assert!(as_item(r"\\server\ab.txt", 0, "ab", &f).is_none());
        assert!(as_item(r"C:\files\ab.txt", 2, "ab", &f).is_none());
        assert_eq!(
            as_item(r"C:\files\Kite", 16, "kit", &f).unwrap().kind,
            Kind::Folder
        );
    }
    #[test]
    #[ignore = "Requires Windows Search and an indexed location"]
    fn windows_search() {
        let _apt = crate::catalog::Apartment::init().unwrap();
        let index = Index::open().unwrap();
        let filters = Exclusions::default();
        for q in ["readme", "kite", "report", "readme", "kite"] {
            let t = std::time::Instant::now();
            let rows = index.query(q, &filters, || false).unwrap();
            println!("{} indexed hits in {:?}", rows.len(), t.elapsed());
            assert!(rows.iter().all(|r| r.name.to_lowercase().contains(q)));
        }
        assert!(index.query("readme", &filters, || true).unwrap().is_empty());
    }
}
