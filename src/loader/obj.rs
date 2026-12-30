use crate::geometry::{Mesh, Triangle};
use crate::math::vec2::Vec2;
use crate::math::vec3::Vec3;
use std::fmt;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

/// Bounds text and derived geometry allocations for this deliberately small importer.
pub const MAX_OBJ_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug)]
pub struct ObjError {
    pub path: PathBuf,
    /// One-based record/attempted read; absent for open failures and empty geometry.
    pub line: Option<usize>,
    pub kind: ObjErrorKind,
}

#[derive(Debug)]
pub enum ObjErrorKind {
    Io {
        operation: &'static str,
        source: io::Error,
    },
    InvalidRecord(String),
    EmptyGeometry,
    InputTooLarge,
}

impl fmt::Display for ObjError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OBJ {}", self.path.display())?;
        if let Some(line) = self.line {
            write!(f, ":{line}")?;
        }
        match &self.kind {
            ObjErrorKind::Io { operation, source } => write!(f, ": {operation}: {source}"),
            ObjErrorKind::InvalidRecord(message) => write!(f, ": {message}"),
            ObjErrorKind::EmptyGeometry => write!(f, ": no triangular textured faces found"),
            ObjErrorKind::InputTooLarge => write!(f, ": input exceeds {MAX_OBJ_BYTES} byte limit"),
        }
    }
}

impl std::error::Error for ObjError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            ObjErrorKind::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

pub fn load_obj(path: impl AsRef<Path>) -> Result<Mesh, ObjError> {
    let path = path.as_ref();
    let file = std::fs::File::open(path).map_err(|source| ObjError {
        path: path.to_owned(),
        line: None,
        kind: ObjErrorKind::Io {
            operation: "open",
            source,
        },
    })?;
    parse_obj(BufReader::new(file), path)
}

/// Parse the documented triangular v/vt subset; return no mesh on any failure.
pub fn parse_obj(reader: impl BufRead, path: impl AsRef<Path>) -> Result<Mesh, ObjError> {
    let path = path.as_ref();
    let mut reader = reader.take((MAX_OBJ_BYTES + 1) as u64);
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut triangles = Vec::new();
    let mut text = String::new();
    let mut bytes = 0;
    let mut line = 0;
    loop {
        text.clear();
        line += 1;
        let error = |kind| ObjError {
            path: path.to_owned(),
            line: Some(line),
            kind,
        };
        let count = reader.read_line(&mut text).map_err(|source| {
            error(ObjErrorKind::Io {
                operation: "read",
                source,
            })
        })?;
        bytes += count;
        if bytes > MAX_OBJ_BYTES {
            return Err(error(ObjErrorKind::InputTooLarge));
        }
        if count == 0 {
            break;
        }
        let parts: Vec<_> = text
            .split('#')
            .next()
            .unwrap_or("")
            .split_whitespace()
            .collect();
        let Some(record) = parts.first() else {
            continue;
        };
        let invalid = |message: String| error(ObjErrorKind::InvalidRecord(message));
        match *record {
            "v" | "vt" => {
                let expected = if *record == "v" { 3 } else { 2 };
                if parts.len() != expected + 1 {
                    return Err(invalid(format!(
                        "{record} requires exactly {expected} components"
                    )));
                }
                let mut values = Vec::with_capacity(expected);
                for token in &parts[1..] {
                    let value = token
                        .parse::<f32>()
                        .map_err(|_| invalid(format!("{record}: invalid number '{token}'")))?;
                    if !value.is_finite() {
                        return Err(invalid(format!("{record}: nonfinite number '{token}'")));
                    }
                    values.push(value);
                }
                if *record == "v" {
                    positions.push(Vec3::new(values[0], values[1], values[2]));
                } else {
                    uvs.push(Vec2 {
                        u: values[0],
                        v: values[1],
                        w: 1.0,
                    });
                }
            }
            "f" => {
                if parts.len() != 4 {
                    return Err(invalid(
                        "f requires exactly three vertices (polygons are unsupported)".into(),
                    ));
                }
                let mut triangle = Triangle::default();
                for (corner, token) in parts[1..].iter().enumerate() {
                    let fields: Vec<_> = token.split('/').collect();
                    if !(fields.len() == 2 || fields.len() == 3)
                        || fields.iter().any(|s| s.is_empty())
                    {
                        return Err(invalid(format!(
                            "face vertex '{token}' requires v/vt or v/vt/vn"
                        )));
                    }
                    let index = |field: &str,
                                 name: &str,
                                 count: usize|
                     -> Result<usize, ObjError> {
                        let value = field.parse::<usize>().ok().filter(|&n| n > 0 && n <= count)
                            .ok_or_else(|| invalid(format!("{name} index '{field}' must be positive and in range 1..={count}")))?;
                        Ok(value - 1)
                    };
                    triangle.p[corner] = positions[index(fields[0], "position", positions.len())?];
                    triangle.uv[corner] = uvs[index(fields[1], "UV", uvs.len())?];
                    // Normals are not used by this renderer. Validate syntax, not vn bounds.
                    if fields.len() == 3
                        && fields[2].parse::<usize>().ok().filter(|&n| n > 0).is_none()
                    {
                        return Err(invalid(format!(
                            "normal index '{}' must be a positive integer (ignored)",
                            fields[2]
                        )));
                    }
                }
                triangles.push(triangle);
            }
            _ => {} // Metadata, including vn, object/group and MTL records, is ignored.
        }
    }
    if triangles.is_empty() {
        return Err(ObjError {
            path: path.to_owned(),
            line: None,
            kind: ObjErrorKind::EmptyGeometry,
        });
    }
    Ok(Mesh { tris: triangles })
}
