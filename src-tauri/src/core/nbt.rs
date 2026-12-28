use flate2::read::{GzDecoder, ZlibDecoder};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

/// Pure-Rust Minecraft Java Edition NBT (Named Binary Tag) AST & parser.
/// Supports GZip, ZLib, and raw uncompressed big-endian NBT streams (level.dat, servers.dat, *.nbt).
#[derive(Debug, Clone)]
pub enum NbtTag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<i8>),
    String(String),
    List(Vec<NbtTag>),
    Compound(BTreeMap<String, NbtTag>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

#[derive(Debug, Clone, Serialize)]
pub struct NbtTreeNode {
    pub name: String,
    pub tag_type: String,
    pub value: String,
    pub child_count: usize,
    pub children: Vec<NbtTreeNode>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NbtInspectResult {
    pub file_name: String,
    pub compression: String,
    pub raw_bytes: usize,
    pub total_nodes: usize,
    pub root: NbtTreeNode,
    pub json_preview: String,
}

impl NbtTag {
    pub fn as_compound(&self) -> Option<&BTreeMap<String, NbtTag>> {
        match self {
            NbtTag::Compound(m) => Some(m),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&NbtTag> {
        self.as_compound()?.get(key)
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            NbtTag::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            NbtTag::Byte(v) => Some(*v as i64),
            NbtTag::Short(v) => Some(*v as i64),
            NbtTag::Int(v) => Some(*v as i64),
            NbtTag::Long(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[NbtTag]> {
        match self {
            NbtTag::List(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    pub fn to_tree_node(&self, name: &str, depth: usize, counter: &mut usize) -> NbtTreeNode {
        *counter += 1;
        match self {
            NbtTag::Byte(v) => NbtTreeNode {
                name: name.to_string(),
                tag_type: "Byte".into(),
                value: format!("{}b", v),
                child_count: 0,
                children: Vec::new(),
            },
            NbtTag::Short(v) => NbtTreeNode {
                name: name.to_string(),
                tag_type: "Short".into(),
                value: format!("{}s", v),
                child_count: 0,
                children: Vec::new(),
            },
            NbtTag::Int(v) => NbtTreeNode {
                name: name.to_string(),
                tag_type: "Int".into(),
                value: v.to_string(),
                child_count: 0,
                children: Vec::new(),
            },
            NbtTag::Long(v) => NbtTreeNode {
                name: name.to_string(),
                tag_type: "Long".into(),
                value: format!("{}L", v),
                child_count: 0,
                children: Vec::new(),
            },
            NbtTag::Float(v) => NbtTreeNode {
                name: name.to_string(),
                tag_type: "Float".into(),
                value: format!("{:.4}f", v),
                child_count: 0,
                children: Vec::new(),
            },
            NbtTag::Double(v) => NbtTreeNode {
                name: name.to_string(),
                tag_type: "Double".into(),
                value: format!("{:.6}d", v),
                child_count: 0,
                children: Vec::new(),
            },
            NbtTag::String(s) => NbtTreeNode {
                name: name.to_string(),
                tag_type: "String".into(),
                value: s.clone(),
                child_count: 0,
                children: Vec::new(),
            },
            NbtTag::ByteArray(arr) => NbtTreeNode {
                name: name.to_string(),
                tag_type: "Byte[]".into(),
                value: format!("[{} 字节]", arr.len()),
                child_count: 0,
                children: Vec::new(),
            },
            NbtTag::IntArray(arr) => {
                let preview = if arr.len() <= 8 {
                    format!("{:?}", arr)
                } else {
                    format!("[{} 个 Int]", arr.len())
                };
                NbtTreeNode {
                    name: name.to_string(),
                    tag_type: "Int[]".into(),
                    value: preview,
                    child_count: 0,
                    children: Vec::new(),
                }
            }
            NbtTag::LongArray(arr) => NbtTreeNode {
                name: name.to_string(),
                tag_type: "Long[]".into(),
                value: format!("[{} 个 Long]", arr.len()),
                child_count: 0,
                children: Vec::new(),
            },
            NbtTag::List(items) => {
                let children = if depth < 12 {
                    items
                        .iter()
                        .take(120)
                        .enumerate()
                        .map(|(i, it)| it.to_tree_node(&format!("[{}]", i), depth + 1, counter))
                        .collect()
                } else {
                    Vec::new()
                };
                NbtTreeNode {
                    name: name.to_string(),
                    tag_type: "List".into(),
                    value: format!("{} 项", items.len()),
                    child_count: items.len(),
                    children,
                }
            }
            NbtTag::Compound(map) => {
                let children = if depth < 12 {
                    map.iter()
                        .take(200)
                        .map(|(k, v)| v.to_tree_node(k, depth + 1, counter))
                        .collect()
                } else {
                    Vec::new()
                };
                NbtTreeNode {
                    name: name.to_string(),
                    tag_type: "Compound".into(),
                    value: format!("{} 字段", map.len()),
                    child_count: map.len(),
                    children,
                }
            }
        }
    }

    pub fn to_json_value(&self, depth: usize) -> serde_json::Value {
        use serde_json::{json, Map, Value};
        if depth > 14 {
            return Value::String("…".into());
        }
        match self {
            NbtTag::Byte(v) => json!(v),
            NbtTag::Short(v) => json!(v),
            NbtTag::Int(v) => json!(v),
            NbtTag::Long(v) => json!(v.to_string()),
            NbtTag::Float(v) => json!(v),
            NbtTag::Double(v) => json!(v),
            NbtTag::String(s) => Value::String(s.clone()),
            NbtTag::ByteArray(a) => json!(format!("ByteArray(len={})", a.len())),
            NbtTag::IntArray(a) => {
                if a.len() <= 16 {
                    json!(a)
                } else {
                    json!(format!("IntArray(len={})", a.len()))
                }
            }
            NbtTag::LongArray(a) => json!(format!("LongArray(len={})", a.len())),
            NbtTag::List(items) => Value::Array(
                items
                    .iter()
                    .take(120)
                    .map(|x| x.to_json_value(depth + 1))
                    .collect(),
            ),
            NbtTag::Compound(map) => {
                let mut obj = Map::new();
                for (k, v) in map.iter().take(200) {
                    obj.insert(k.clone(), v.to_json_value(depth + 1));
                }
                Value::Object(obj)
            }
        }
    }
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| "NBT 偏移溢出".to_string())?;
        if end > self.data.len() {
            return Err("NBT 数据意外截断".to_string());
        }
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8, String> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_i8(&mut self) -> Result<i8, String> {
        Ok(self.read_u8()? as i8)
    }

    fn read_u16(&mut self) -> Result<u16, String> {
        let b = self.read_bytes(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }

    fn read_i16(&mut self) -> Result<i16, String> {
        Ok(self.read_u16()? as i16)
    }

    fn read_i32(&mut self) -> Result<i32, String> {
        let b = self.read_bytes(4)?;
        Ok(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_i64(&mut self) -> Result<i64, String> {
        let b = self.read_bytes(8)?;
        Ok(i64::from_be_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_f32(&mut self) -> Result<f32, String> {
        let b = self.read_bytes(4)?;
        Ok(f32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_f64(&mut self) -> Result<f64, String> {
        let b = self.read_bytes(8)?;
        Ok(f64::from_be_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_string(&mut self) -> Result<String, String> {
        let len = self.read_u16()? as usize;
        let bytes = self.read_bytes(len)?;
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    fn read_payload(&mut self, tag_id: u8, depth: usize) -> Result<NbtTag, String> {
        if depth > 64 {
            return Err("NBT 嵌套层数超过安全上限 (64)".into());
        }
        match tag_id {
            1 => Ok(NbtTag::Byte(self.read_i8()?)),
            2 => Ok(NbtTag::Short(self.read_i16()?)),
            3 => Ok(NbtTag::Int(self.read_i32()?)),
            4 => Ok(NbtTag::Long(self.read_i64()?)),
            5 => Ok(NbtTag::Float(self.read_f32()?)),
            6 => Ok(NbtTag::Double(self.read_f64()?)),
            7 => {
                let len = self.read_i32()?;
                if len < 0 || len > 16_000_000 {
                    return Err("NBT ByteArray 长度异常".into());
                }
                let raw = self.read_bytes(len as usize)?;
                Ok(NbtTag::ByteArray(raw.iter().map(|&b| b as i8).collect()))
            }
            8 => Ok(NbtTag::String(self.read_string()?)),
            9 => {
                let elem_id = self.read_u8()?;
                let len = self.read_i32()?;
                if len <= 0 {
                    return Ok(NbtTag::List(Vec::new()));
                }
                if len > 200_000 {
                    return Err("NBT List 长度超出上限".into());
                }
                let mut items = Vec::with_capacity((len as usize).min(256));
                for _ in 0..len {
                    items.push(self.read_payload(elem_id, depth + 1)?);
                }
                Ok(NbtTag::List(items))
            }
            10 => {
                let mut map = BTreeMap::new();
                loop {
                    let child_id = self.read_u8()?;
                    if child_id == 0 {
                        break;
                    }
                    let key = self.read_string()?;
                    let val = self.read_payload(child_id, depth + 1)?;
                    map.insert(key, val);
                }
                Ok(NbtTag::Compound(map))
            }
            11 => {
                let len = self.read_i32()?;
                if len < 0 || len > 4_000_000 {
                    return Err("NBT IntArray 长度异常".into());
                }
                let mut out = Vec::with_capacity((len as usize).min(256));
                for _ in 0..len {
                    out.push(self.read_i32()?);
                }
                Ok(NbtTag::IntArray(out))
            }
            12 => {
                let len = self.read_i32()?;
                if len < 0 || len > 2_000_000 {
                    return Err("NBT LongArray 长度异常".into());
                }
                let mut out = Vec::with_capacity((len as usize).min(256));
                for _ in 0..len {
                    out.push(self.read_i64()?);
                }
                Ok(NbtTag::LongArray(out))
            }
            other => Err(format!("未知 NBT Tag ID: {}", other)),
        }
    }
}

pub fn parse_nbt_bytes(raw: &[u8]) -> Result<(String, String, NbtTag), String> {
    if raw.len() < 3 {
        return Err("文件过小，不是有效的 NBT 文件".into());
    }
    let (compression, decoded): (&str, Vec<u8>) = if raw[0] == 0x1F && raw[1] == 0x8B {
        let mut dec = GzDecoder::new(raw);
        let mut buf = Vec::new();
        dec.read_to_end(&mut buf)
            .map_err(|e| format!("GZip 解压失败: {}", e))?;
        ("GZip", buf)
    } else if raw[0] == 0x78 && matches!(raw[1], 0x01 | 0x5E | 0x9C | 0xDA) {
        let mut dec = ZlibDecoder::new(raw);
        let mut buf = Vec::new();
        dec.read_to_end(&mut buf)
            .map_err(|e| format!("ZLib 解压失败: {}", e))?;
        ("ZLib", buf)
    } else {
        ("未压缩 Raw", raw.to_vec())
    };

    let mut cur = Cursor::new(&decoded);
    let root_id = cur.read_u8()?;
    if root_id != 10 {
        return Err(format!("NBT 根节点必须是 Compound(10)，实际为 {}", root_id));
    }
    let root_name = cur.read_string()?;
    let root = cur.read_payload(10, 0)?;
    Ok((compression.into(), root_name, root))
}

pub fn parse_nbt_file(path: &Path) -> Result<(String, String, NbtTag), String> {
    let raw = fs::read(path).map_err(|e| format!("读取文件失败: {}", e))?;
    if raw.len() > 32 * 1024 * 1024 {
        return Err("文件大于 32 MB，暂不支持直接解析".into());
    }
    parse_nbt_bytes(&raw)
}

pub fn inspect_nbt_file(path: &Path) -> Result<NbtInspectResult, String> {
    let raw = fs::read(path).map_err(|e| format!("读取文件失败: {}", e))?;
    let raw_bytes = raw.len();
    let (compression, root_name, tag) = parse_nbt_bytes(&raw)?;
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown.nbt")
        .to_string();
    let mut total_nodes = 0usize;
    let display_root = if root_name.is_empty() {
        file_name.clone()
    } else {
        root_name
    };
    let root = tag.to_tree_node(&display_root, 0, &mut total_nodes);
    let json_val = tag.to_json_value(0);
    let mut json_preview = serde_json::to_string_pretty(&json_val).unwrap_or_default();
    if json_preview.len() > 28_000 {
        json_preview.truncate(28_000);
        json_preview.push_str("\n…（已截断，完整结构可在上方树形浏览器展开）");
    }
    Ok(NbtInspectResult {
        file_name,
        compression,
        raw_bytes,
        total_nodes,
        root,
        json_preview,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;

    fn sample_raw_nbt() -> Vec<u8> {
        let mut b = Vec::new();
        // Root Compound ""
        b.push(10);
        b.extend_from_slice(&0u16.to_be_bytes());
        // String "LevelName" = "TsuruWorld"
        b.push(8);
        b.extend_from_slice(&9u16.to_be_bytes());
        b.extend_from_slice(b"LevelName");
        b.extend_from_slice(&10u16.to_be_bytes());
        b.extend_from_slice(b"TsuruWorld");
        // Int "GameType" = 1
        b.push(3);
        b.extend_from_slice(&8u16.to_be_bytes());
        b.extend_from_slice(b"GameType");
        b.extend_from_slice(&1i32.to_be_bytes());
        // List<Int> "Scores" = [10, 20]
        b.push(9);
        b.extend_from_slice(&6u16.to_be_bytes());
        b.extend_from_slice(b"Scores");
        b.push(3); // element type Int
        b.extend_from_slice(&2i32.to_be_bytes());
        b.extend_from_slice(&10i32.to_be_bytes());
        b.extend_from_slice(&20i32.to_be_bytes());
        // End root Compound
        b.push(0);
        b
    }

    #[test]
    fn parses_raw_and_gzip_nbt() {
        let raw = sample_raw_nbt();
        let (comp, _name, root) = parse_nbt_bytes(&raw).expect("raw nbt should parse");
        assert!(comp.contains("Raw"));
        assert_eq!(root.get("LevelName").and_then(|t| t.as_str()), Some("TsuruWorld"));
        assert_eq!(root.get("GameType").and_then(|t| t.as_i64()), Some(1));
        assert_eq!(root.get("Scores").and_then(|t| t.as_list()).map(|l| l.len()), Some(2));

        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        enc.write_all(&raw).unwrap();
        let gz = enc.finish().unwrap();
        let (gcomp, _, groot) = parse_nbt_bytes(&gz).expect("gzip nbt should parse");
        assert_eq!(gcomp, "GZip");
        assert_eq!(groot.get("LevelName").and_then(|t| t.as_str()), Some("TsuruWorld"));
    }

    #[test]
    fn rejects_invalid_nbt_root() {
        assert!(parse_nbt_bytes(&[3, 0, 0]).is_err());
        assert!(parse_nbt_bytes(&[]).is_err());
    }
}
