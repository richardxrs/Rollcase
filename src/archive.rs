//! The preview has exactly one production root. No 1.x discovery, fallback,
//! import-on-launch, migration or shared preferences.
use crate::{bitmap, mac::*};
use std::{
    collections::{HashMap, HashSet},
    ffi::{c_char, CStr, CString},
    fs,
    io::Write,
    path::{Path, PathBuf},
    ptr::null,
};
pub type Result<T> = std::result::Result<T, String>;
pub const LOCATION: &str = "Rollcase Metal Preview";
pub const FIELDS: [&str; 8] = [
    "stock",
    "title",
    "camera",
    "lens",
    "location",
    "date",
    "development",
    "notes",
];
pub type Fields = [String; 8];
#[derive(Clone, Debug)]
pub struct Photo {
    pub name: String,
    pub preview: PathBuf,
    pub full: PathBuf,
    pub original: String,
}
#[derive(Clone, Debug, Default)]
pub struct Roll {
    pub id: String,
    pub data: Fields,
    pub photos: Vec<Photo>,
}
impl Roll {
    pub fn title(&self) -> &str {
        if self.data[1].is_empty() {
            &self.data[0]
        } else {
            &self.data[1]
        }
    }
    pub fn stock(&self) -> &str {
        &self.data[0]
    }
    pub fn date(&self) -> String {
        let s = &self.data[5];
        let parts = s.split('-').collect::<Vec<_>>();
        if let [y, m, d] = &parts[..] {
            if let (Ok(m), Ok(d)) = (m.parse::<usize>(), d.parse::<u32>()) {
                if (1..=12).contains(&m) {
                    return format!(
                        "{} {}, {}",
                        [
                            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
                            "Nov", "Dec"
                        ][m - 1],
                        d,
                        y
                    );
                }
            }
        }
        s.clone()
    }
}
#[link(name = "sqlite3")]
extern "C" {
    fn sqlite3_open(name: *const c_char, db: *mut Id) -> i32;
    fn sqlite3_close(db: Id) -> i32;
    fn sqlite3_busy_timeout(db: Id, ms: i32) -> i32;
    fn sqlite3_prepare_v2(
        db: Id,
        sql: *const c_char,
        len: i32,
        st: *mut Id,
        tail: *const Id,
    ) -> i32;
    fn sqlite3_step(st: Id) -> i32;
    fn sqlite3_finalize(st: Id) -> i32;
    fn sqlite3_bind_text(st: Id, i: i32, s: *const c_char, n: i32, destructor: Id) -> i32;
    fn sqlite3_column_count(st: Id) -> i32;
    fn sqlite3_column_text(st: Id, i: i32) -> *const c_char;
    fn sqlite3_errmsg(db: Id) -> *const c_char;
}
struct Statement(Id);
impl Drop for Statement {
    fn drop(&mut self) {
        unsafe {
            sqlite3_finalize(self.0);
        }
    }
}
pub struct Archive {
    pub root: PathBuf,
    db: Id,
}
impl Drop for Archive {
    fn drop(&mut self) {
        unsafe {
            sqlite3_close(self.db);
        }
    }
}
fn io<T>(r: std::io::Result<T>) -> Result<T> {
    r.map_err(|e| e.to_string())
}
fn encode(v: Id) -> Result<String> {
    let data =
        m!(cls("NSJSONSerialization"),"dataWithJSONObject:options:error:",v=>Id,0=>usize,NIL=>Id);
    if data.is_null() {
        return Err("Failed to encode metadata".into());
    }
    Ok(string(
        Owned(m!(m!(cls("NSString"),"alloc"),"initWithData:encoding:",data=>Id,4=>usize)).0,
    ))
}
fn decode(s: &str) -> Result<Id> {
    let bytes = m!(ns(s),"dataUsingEncoding:",4=>usize);
    let obj = m!(cls("NSJSONSerialization"),"JSONObjectWithData:options:error:",bytes=>Id,1=>usize,NIL=>Id);
    if obj.is_null() {
        Err("Damaged Rollcase metadata".into())
    } else {
        Ok(obj)
    }
}
fn require(v: Id, ty: &str) -> Result<Id> {
    if m!(v,"isKindOfClass:",cls(ty)=>Id;bool) {
        Ok(v)
    } else {
        Err("Unexpected catalogue data".into())
    }
}
fn val(v: Id, k: &str) -> Result<String> {
    let o = get(v, k);
    if o.is_null() {
        return Ok(String::new());
    }
    Ok(string(require(o, "NSString")?))
}
fn metadata(data: &Fields) -> Id {
    let d = dict();
    for (k, s) in FIELDS.iter().zip(data) {
        put(d, ns(k), ns(s))
    }
    d
}
fn frames(r: &Roll) -> Id {
    let list = m!(cls("NSMutableArray"), "array");
    for p in &r.photos {
        let d = dict();
        for (k, s) in [("original", &p.original), ("name", &p.name)] {
            put(d, ns(k), ns(s))
        }
        for (key, path) in [("src", &p.preview), ("full", &p.full)] {
            let url = format!(
                "rollcase://library/{}/{}",
                r.id,
                path.file_name().unwrap().to_string_lossy()
            );
            put(d, ns(key), ns(&url));
        }
        set!(list,"addObject:",d=>Id)
    }
    list
}
fn manifest(dir: &Path, r: &Roll) -> Result<()> {
    let d = metadata(&r.data);
    put(d, ns("id"), ns(&r.id));
    put(d, ns("photos"), frames(r));
    let src = dir.join("Roll.json.part");
    let mut f = io(fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&src))?;
    let result = (|| {
        io(f.write_all(encode(d)?.as_bytes()))?;
        io(f.sync_all())?;
        io(fs::rename(&src, dir.join("Roll.json")))
    })();
    if result.is_err() {
        let _ = fs::remove_file(src);
    }
    result
}
fn check_dir(p: &Path) -> Result<()> {
    if p.is_symlink() {
        return Err("The preview library cannot use a symbolic link.".into());
    }
    io(fs::create_dir_all(p))
}
fn uuid_ok(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}
impl Archive {
    pub fn preview() -> Result<Self> {
        let urls = m!(m!(cls("NSFileManager"),"defaultManager"),"URLsForDirectory:inDomains:",14=>usize,1=>usize);
        if count(urls) == 0 {
            return Err("Application Support unavailable".into());
        }
        Self::open(url_path(item(urls, 0)).join(LOCATION))
    }
    fn open(root: PathBuf) -> Result<Self> {
        if root.file_name().and_then(|s| s.to_str()) != Some(LOCATION) {
            return Err("Unexpected preview location".into());
        }
        check_dir(&root)?;
        for s in ["Rolls", "Importing", "Recently Removed"] {
            check_dir(&root.join(s))?
        }
        for name in [
            "Library.sqlite3",
            "Library.sqlite3-wal",
            "Library.sqlite3-shm",
            "Library.sqlite3-journal",
        ] {
            if root.join(name).is_symlink() {
                return Err("Refusing a linked catalogue".into());
            }
        }
        let path = CString::new(root.join("Library.sqlite3").as_os_str().as_encoded_bytes())
            .map_err(|e| e.to_string())?;
        let mut db = NIL;
        let rc = unsafe { sqlite3_open(path.as_ptr(), &mut db) };
        let lib = Self { db, root };
        if rc != 0 {
            return Err("Could not open the preview catalogue.".into());
        }
        unsafe {
            sqlite3_busy_timeout(lib.db, 4000);
        }
        for q in ["CREATE TABLE IF NOT EXISTS rolls(id TEXT PRIMARY KEY, metadata TEXT NOT NULL, frames TEXT NOT NULL)","CREATE TABLE IF NOT EXISTS preferences(key TEXT PRIMARY KEY,value TEXT NOT NULL)","CREATE TABLE IF NOT EXISTS stars(roll TEXT,frame INTEGER,PRIMARY KEY(roll,frame))"]{lib.query(q,&[])?;}
        Ok(lib)
    }
    fn query(&self, q: &str, args: &[&str]) -> Result<Vec<Vec<String>>> {
        let mut rows = Vec::new();
        let q = CString::new(q).unwrap();
        let values = args
            .iter()
            .map(|a| CString::new(*a).map_err(|_| "Invalid null character".to_string()))
            .collect::<Result<Vec<_>>>()?;
        unsafe {
            let fail = || {
                CStr::from_ptr(sqlite3_errmsg(self.db))
                    .to_string_lossy()
                    .into_owned()
            };
            let mut raw = NIL;
            if sqlite3_prepare_v2(self.db, q.as_ptr(), -1, &mut raw, null()) != 0 {
                return Err(fail());
            }
            let st = Statement(raw);
            // SQLITE_STATIC is valid until the statement drops, before values.
            for (i, v) in values.iter().enumerate() {
                if sqlite3_bind_text(st.0, i as i32 + 1, v.as_ptr(), -1, NIL) != 0 {
                    return Err(fail());
                }
            }
            loop {
                match sqlite3_step(st.0) {
                    100 => {
                        let mut row = vec![];
                        for i in 0..sqlite3_column_count(st.0) {
                            let p = sqlite3_column_text(st.0, i);
                            if p.is_null() {
                                return Err("Unexpected null in catalogue".into());
                            }
                            row.push(CStr::from_ptr(p).to_string_lossy().into_owned())
                        }
                        rows.push(row)
                    }
                    101 => return Ok(rows),
                    _ => return Err(fail()),
                }
            }
        }
    }
    pub fn load(&self) -> Result<Vec<Roll>> {
        let mut rolls = vec![];
        for row in self.query("SELECT id,metadata,frames FROM rolls ORDER BY rowid", &[])? {
            let _pool = Pool::new();
            let id = &row[0];
            if !uuid_ok(id) {
                return Err("Invalid roll ID".into());
            }
            let d = require(decode(&row[1])?, "NSDictionary")?;
            let a = require(decode(&row[2])?, "NSArray")?;
            let mut roll = Roll {
                id: id.clone(),
                ..Roll::default()
            };
            for (i, k) in FIELDS.iter().enumerate() {
                roll.data[i] = val(d, k)?
            }
            let dir = self.root.join("Rolls").join(id);
            if dir.is_symlink() {
                return Err("Refusing a linked roll".into());
            }
            for i in 0..count(a) {
                let f = require(item(a, i), "NSDictionary")?;
                let stem = format!("{:03}", i + 1);
                let original = val(f, "original")?;
                let ext = original.split_once('.').map(|p| p.1).unwrap_or("");
                if !["jpg", "jpeg", "png", "heic", "heif", "tif", "tiff", "webp"].contains(&ext)
                    || original != format!("{stem}.{ext}")
                {
                    return Err("Invalid scan path.".into());
                }
                let preview = dir.join(format!("{stem}-preview.jpg"));
                let full = if ["heic", "heif", "tif", "tiff"].contains(&ext) {
                    dir.join(format!("{stem}-display.jpg"))
                } else {
                    dir.join(&original)
                };
                if preview.is_symlink() || full.is_symlink() {
                    return Err("Refusing a linked image".into());
                }
                roll.photos.push(Photo {
                    name: val(f, "name")?,
                    preview,
                    full,
                    original,
                })
            }
            if roll.photos.is_empty() {
                return Err("Empty roll in catalogue.".into());
            }
            rolls.push(roll)
        }
        Ok(rolls)
    }
    pub fn preferences(&self) -> Result<HashMap<String, String>> {
        Ok(self
            .query("SELECT key,value FROM preferences", &[])?
            .into_iter()
            .map(|r| (r[0].clone(), r[1].clone()))
            .collect())
    }
    pub fn pref(&self, key: &str, value: &str) -> Result<()> {
        self.query(
            "INSERT OR REPLACE INTO preferences VALUES (?,?)",
            &[key, value],
        )?;
        Ok(())
    }
    pub fn stars(&self) -> Result<HashSet<(String, usize)>> {
        // 2.0.0 could favorite a bundled frame. Ignore orphan favorites without
        // modifying a previous installation's preferences or catalogue.
        self.query(
            "SELECT roll,frame FROM stars JOIN rolls ON rolls.id=stars.roll",
            &[],
        )?
        .into_iter()
        .map(|r| Ok((r[0].clone(), r[1].parse().map_err(|_| "Invalid favorite")?)))
        .collect()
    }
    pub fn star(&self, id: &str, i: usize, on: bool) -> Result<()> {
        self.query(
            if on {
                "INSERT OR IGNORE INTO stars VALUES (?,?)"
            } else {
                "DELETE FROM stars WHERE roll=? AND frame=?"
            },
            &[id, &i.to_string()],
        )?;
        Ok(())
    }
    pub fn commit(&self, mut staged: Staged) -> Result<Roll> {
        let r = &staged.roll;
        let (meta, photos) = (encode(metadata(&r.data))?, encode(frames(r))?);
        let dest = self.root.join("Rolls").join(&r.id);
        if dest.exists() {
            return Err("Roll already exists.".into());
        }
        io(fs::rename(&staged.dir, &dest))?;
        if let Err(e) = self.query("INSERT INTO rolls VALUES (?,?,?)", &[&r.id, &meta, &photos]) {
            let _ = fs::rename(&dest, &staged.dir);
            return Err(e);
        }
        Ok(std::mem::take(&mut staged.roll))
    }
    pub fn edit(&self, r: &Roll) -> Result<()> {
        if !uuid_ok(&r.id) || r.data[0].trim().is_empty() {
            return Err("A film stock is required.".into());
        }
        let dir = self.root.join("Rolls").join(&r.id);
        self.query("BEGIN IMMEDIATE", &[])?;
        let result = (|| {
            self.query(
                "UPDATE rolls SET metadata=? WHERE id=?",
                &[&encode(metadata(&r.data))?, &r.id],
            )?;
            manifest(&dir, r)?;
            self.query("COMMIT", &[])?;
            Ok(())
        })();
        if result.is_err() {
            let _ = self.query("ROLLBACK", &[]);
        }
        result
    }
    pub fn remove(&self, id: &str) -> Result<()> {
        if !uuid_ok(id) {
            return Err("Invalid roll".into());
        }
        let from = self.root.join("Rolls").join(id);
        let to = self.root.join("Recently Removed").join(id);
        if self.root.is_symlink()
            || from.is_symlink()
            || self.root.join("Rolls").is_symlink()
            || self.root.join("Recently Removed").is_symlink()
        {
            return Err("Cannot move a roll through a symbolic link.".into());
        }
        if !from.is_dir() {
            return Err("The roll folder is missing. Check the library in Finder.".into());
        }
        if to.is_symlink() || io(to.try_exists())? {
            return Err("This roll is already in Recently Removed.".into());
        }
        self.query("BEGIN IMMEDIATE", &[])?;
        let mut moved = false;
        let result = (|| {
            self.query("DELETE FROM stars WHERE roll=?", &[id])?;
            self.query("DELETE FROM rolls WHERE id=?", &[id])?;
            self.query(
                "DELETE FROM preferences WHERE key='latest' AND value=?",
                &[id],
            )?;
            io(fs::rename(&from, &to))?;
            moved = true;
            self.query("COMMIT", &[])?;
            Ok(())
        })();
        if result.is_err() {
            let _ = self.query("ROLLBACK", &[]);
            if moved {
                io(fs::rename(to, from))?
            }
        }
        result
    }
}
pub struct Staged {
    dir: PathBuf,
    roll: Roll,
}
impl Drop for Staged {
    fn drop(&mut self) {
        if self.dir.exists() {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
}
pub fn sort(files: &mut [PathBuf]) {
    files.sort_by(|a, b| {
        let left = ns(&a.file_name().unwrap_or_default().to_string_lossy());
        let right = ns(&b.file_name().unwrap_or_default().to_string_lossy());
        m!(left,"localizedStandardCompare:",right=>Id;isize).cmp(&0)
    })
}
/// Staging runs on a worker. Only the main thread owns the SQLite connection.
pub fn stage(
    root: &Path,
    data: Fields,
    mut files: Vec<PathBuf>,
    progress: impl Fn(usize),
) -> Result<Staged> {
    let _pool = Pool::new();
    if files.is_empty() || data[0].trim().is_empty() {
        return Err("Select scans and enter a stock.".into());
    }
    let id = string(m!(m!(cls("NSUUID"), "UUID"), "UUIDString"));
    let dir = root.join("Importing").join(&id);
    io(fs::create_dir(&dir))?;
    let dest = root.join("Rolls").join(&id);
    let mut result = Staged {
        dir,
        roll: Roll {
            id,
            data,
            ..Roll::default()
        },
    };
    sort(&mut files);
    for (idx, path) in files.into_iter().enumerate() {
        let _pool = Pool::new();
        progress(idx + 1);
        let stem = format!("{:03}", idx + 1);
        let tmp = result.dir.join("original.part");
        if !path.is_file() {
            return Err("Select individual scans.".into());
        }
        io(fs::copy(&path, &tmp))?;
        let (ext, display) = bitmap::previews(&tmp, &result.dir, &stem)?;
        let original = format!("{stem}.{ext}");
        io(fs::rename(&tmp, result.dir.join(&original)))?;
        result.roll.photos.push(Photo {
            name: path.file_name().unwrap().to_string_lossy().into_owned(),
            preview: dest.join(format!("{stem}-preview.jpg")),
            full: if display {
                dest.join(format!("{stem}-display.jpg"))
            } else {
                dest.join(&original)
            },
            original,
        });
    }
    manifest(&result.dir, &result.roll)?;
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delete_from_filtered_grid_and_last_strip_survives_relaunch() {
        use crate::browser::{Action as A, Browser, Effect, Panel};
        let _pool = Pool::new();
        let dir = std::env::temp_dir().join(format!("RollcaseDelete-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let root = dir.join(LOCATION);
        let archive = Archive::open(root.clone()).unwrap();
        let fresh = Browser::from_archive(&archive, true).unwrap();
        assert!(fresh.all.is_empty() && fresh.visible.is_empty());
        let original = dir.join("original.jpg");
        fs::copy(resources().join("photos/3-1.jpg"), &original).unwrap();
        let bytes = fs::read(&original).unwrap();
        let mut ids = vec![];
        for (title, camera) in [("Hidden", "S2"), ("First", "FM2"), ("Second", "FM2")] {
            let mut fields = Fields::default();
            fields[0] = "Kodak Gold 200".into();
            fields[1] = title.into();
            fields[2] = camera.into();
            let staged = stage(&root, fields, vec![original.clone()], |_| {}).unwrap();
            let roll = archive.commit(staged).unwrap();
            archive.star(&roll.id, 0, true).unwrap();
            ids.push(roll.id);
        }
        archive.pref("demo", "1").unwrap();
        archive.pref("latest", "sample-3").unwrap();
        archive.star("sample-3", 0, true).unwrap();
        let mut b = Browser::from_archive(&archive, true).unwrap();
        assert_eq!(b.stars.len(), 3);
        assert!(!b.stars.contains(&("sample-3".into(), 0)));
        assert_eq!(b.visible.len(), 3);
        assert_eq!(b.id(), ids[0]);
        b.perform(A::Filter);
        b.form[2] = "FM2".into();
        b.perform(A::Apply);
        assert_eq!(b.visible, [1, 2]);
        b.perform(A::Grid);
        b.perform(A::DeleteCard(1));
        b.perform(A::ConfirmDelete);
        let Some(Effect::Delete(id)) = b.effects.pop() else {
            panic!("Missing delete request")
        };
        assert_eq!(id, ids[2]);
        assert!(b.delete_roll(&ids[1], &archive).is_err());
        // Simulate an occupied destination. No selection or metadata may change.
        let to = root.join("Recently Removed").join(&id);
        fs::create_dir(&to).unwrap();
        assert!(b.delete_roll(&id, &archive).is_err());
        assert_eq!(b.visible, [1, 2]);
        assert_eq!(archive.stars().unwrap().len(), 3);
        assert_eq!(archive.load().unwrap().len(), 3);
        fs::remove_dir(&to).unwrap();
        b.delete_roll(&id, &archive).unwrap();
        assert_eq!(b.id(), ids[1]);
        assert!(b.grid);
        assert_eq!(b.visible, [1]);
        assert_eq!(fs::read(to.join("001.jpg")).unwrap(), bytes);
        assert!(to.join("Roll.json").is_file());
        assert_eq!(b.stars.len(), 2);
        assert_eq!(archive.stars().unwrap(), b.stars);
        assert!(b.delete_roll(&id, &archive).is_err());
        b.perform(A::Card(0));
        b.perform(A::Delete);
        b.perform(A::ConfirmDelete);
        let Some(Effect::Delete(id)) = b.effects.pop() else {
            panic!("Missing strip request")
        };
        b.delete_roll(&id, &archive).unwrap();
        assert!(b.visible.is_empty());
        assert!(b.strip.is_none());
        assert_eq!(b.panel, Panel::None);
        b.perform(A::Clear);
        b.perform(A::Shelf);
        assert_eq!(b.id(), ids[0]);
        archive.pref("latest", &ids[0]).unwrap();
        b.perform(A::Open);
        b.perform(A::Edit);
        b.perform(A::Delete);
        b.perform(A::ConfirmDelete);
        let Some(Effect::Delete(id)) = b.effects.pop() else {
            panic!("Missing details request")
        };
        b.delete_roll(&id, &archive).unwrap();
        assert!(b.all.is_empty() && b.visible.is_empty() && b.strip.is_none());
        assert!(!b.can_delete());
        assert_eq!(b.panel, Panel::None);
        drop(archive);
        let reopened = Archive::open(root.clone()).unwrap();
        assert!(Browser::from_archive(&reopened, true)
            .unwrap()
            .all
            .is_empty());
        assert!(reopened.stars().unwrap().is_empty());
        assert!(!reopened.preferences().unwrap().contains_key("latest"));
        assert_eq!(fs::read(&original).unwrap(), bytes);
        for id in ids {
            let removed = root.join("Recently Removed").join(&id);
            assert!(removed.join("Roll.json").is_file());
            assert_eq!(fs::read(removed.join("001.jpg")).unwrap(), bytes);
            assert!(!root.join("Rolls").join(id).exists());
        }
        drop(reopened);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn isolated_round_trip() {
        let _p = Pool::new();
        let dir = std::env::temp_dir().join(format!("RollcaseQA-{}", std::process::id()));
        io(fs::create_dir(&dir)).unwrap();
        let root = dir.join(LOCATION);
        assert!(Archive::open(dir.join("Rollcase")).is_err());
        let a = Archive::open(root.clone()).unwrap();
        let mut data = Fields::default();
        data[0] = "Kodak Gold 200".into();
        data[7] = "杭州 • test's\nnotes".into();
        let files = [dir.join("10.jpg"), dir.join("2.jpg")];
        for f in &files {
            fs::copy(resources().join("photos/3-1.jpg"), f).unwrap();
        }
        let mut roll = a
            .commit(stage(&root, data.clone(), files.to_vec(), |_| {}).unwrap())
            .unwrap();
        assert_eq!(roll.photos[0].name, "2.jpg");
        assert_eq!(
            fs::read(&files[0]).unwrap(),
            fs::read(&roll.photos[1].full).unwrap()
        );
        assert!(bitmap::read(&roll.photos[0].preview, 1024).unwrap().w <= 1024);
        a.star(&roll.id, 1, true).unwrap();
        a.pref("dark", "1").unwrap();
        roll.data[1] = "Updated".into();
        a.edit(&roll).unwrap();
        drop(a);
        let a = Archive::open(root.clone()).unwrap();
        assert_eq!(a.preferences().unwrap()["dark"], "1");
        assert!(a.stars().unwrap().contains(&(roll.id.clone(), 1)));
        assert_eq!(a.load().unwrap()[0].data, roll.data);
        fs::write(&files[0], b"bad").unwrap();
        assert!(stage(&root, data, files.to_vec(), |_| {}).is_err());
        assert_eq!(fs::read_dir(root.join("Importing")).unwrap().count(), 0);
        assert_eq!(a.load().unwrap().len(), 1);
        a.remove(&roll.id).unwrap();
        assert!(a.stars().unwrap().is_empty());
        assert!(a.load().unwrap().is_empty());
        assert!(root
            .join("Recently Removed")
            .join(roll.id)
            .join("Roll.json")
            .is_file());
        drop(a);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
#[test]
fn linked_preview_cannot_write_another_catalogue() {
    use std::os::unix::fs::symlink;
    let sandbox = std::env::temp_dir().join(format!("RollcaseIsolation-{}", std::process::id()));
    let preview = sandbox.join(LOCATION);
    let other = sandbox.join("other");
    fs::create_dir(&sandbox).unwrap();
    fs::create_dir(&other).unwrap();
    let sentinel = other.join("Library.sqlite3");
    fs::write(&sentinel, b"unrelated catalogue").unwrap();
    symlink(&other, &preview).unwrap();
    assert!(Archive::open(preview.clone()).is_err());
    fs::remove_file(&preview).unwrap();
    fs::create_dir(&preview).unwrap();
    symlink(&other, preview.join("Rolls")).unwrap();
    assert!(Archive::open(preview.clone()).is_err());
    fs::remove_file(preview.join("Rolls")).unwrap();
    symlink(&sentinel, preview.join("Library.sqlite3")).unwrap();
    assert!(Archive::open(preview).is_err());
    assert_eq!(fs::read(&sentinel).unwrap(), b"unrelated catalogue");
    assert_eq!(fs::read_dir(other).unwrap().count(), 1);
    fs::remove_dir_all(sandbox).unwrap();
}
