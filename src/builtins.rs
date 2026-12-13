//! Built-in functions exposed to Javser source programs.
use std::{fs, io::{self, Write}, path::Path, sync::atomic::{AtomicU64, Ordering}, time::{Duration, SystemTime, UNIX_EPOCH}};
use crate::{data_structures::JavserValue, error_handling::{JavserError, JavserResult}, runtime::to_display_string};

static RANDOM_STATE: AtomicU64 = AtomicU64::new(0x9e3779b97f4a7c15);

pub fn is_builtin(name: &str) -> bool {
    matches!(name, "output"|"input"|"print_error"|"typeof"|"to_string"|"to_int"|"to_float"|"to_bool"|
        "len"|"upper"|"lower"|"trim"|"contains"|"starts_with"|"ends_with"|"replace"|"substring"|
        "abs"|"min"|"max"|"round"|"floor"|"ceil"|"random"|
        "read_file"|"write_file"|"append_file"|"file_exists"|"delete_file"|
        "sleep"|"exit"|"clear"|"get_env"|"current_time")
}

pub fn return_type(name: &str) -> Option<&'static str> {
    Some(match name {
        "output"|"print_error"|"clear"|"sleep"|"exit"|"write_file"|"append_file"|"delete_file" => "null",
        "input"|"to_string"|"upper"|"lower"|"trim"|"replace"|"substring"|"read_file"|"get_env" => "string",
        "typeof" => "string",
        "to_int"|"len"|"abs"|"min"|"max"|"round"|"floor"|"ceil"|"current_time"|"random" => "int",
        "to_float" => "float",
        "to_bool"|"contains"|"starts_with"|"ends_with"|"file_exists" => "bool",
        _ => return None,
    })
}

fn arity(name: &str, args: &[JavserValue], min: usize, max: usize) -> JavserResult<()> {
    if args.len() < min || args.len() > max {
        return Err(JavserError::runtime(format!("{name}() expects {min}..={max} argument(s), got {}", args.len())));
    }
    Ok(())
}
fn string<'a>(name: &str, value: &'a JavserValue, index: usize) -> JavserResult<&'a str> {
    if let JavserValue::String(s) = value { Ok(s) } else {
        Err(JavserError::type_error(format!("{name}() argument {} must be string, found {}", index+1, value.type_name())))
    }
}
fn number(name: &str, value: &JavserValue, index: usize) -> JavserResult<f64> {
    match value { JavserValue::Int(v) => Ok(*v as f64), JavserValue::Float(v) => Ok(*v),
        _ => Err(JavserError::type_error(format!("{name}() argument {} must be numeric", index+1))) }
}
fn integer(name: &str, value: &JavserValue, index: usize) -> JavserResult<i64> {
    if let JavserValue::Int(v) = value { Ok(*v) } else {
        Err(JavserError::type_error(format!("{name}() argument {} must be int", index+1)))
    }
}
fn null() -> JavserValue { JavserValue::Null }

pub fn call(name: &str, args: Vec<JavserValue>) -> JavserResult<JavserValue> {
    use JavserValue::*;
    match name {
        "output" | "print_error" => {
            arity(name, &args, 1, 1)?;
            let text = to_display_string(&args[0])?;
            if name == "output" { println!("{text}"); } else { eprintln!("{text}"); }
            Ok(null())
        }
        "input" => {
            arity(name, &args, 0, 1)?;
            if let Some(prompt) = args.first() { print!("{}", to_display_string(prompt)?); io::stdout().flush().map_err(io_error)?; }
            let mut line = std::string::String::new();
            io::stdin().read_line(&mut line).map_err(io_error)?;
            if line.ends_with('\n') { line.pop(); if line.ends_with('\r') { line.pop(); } }
            Ok(String(line))
        }
        "clear" => { arity(name,&args,0,0)?; print!("\x1b[2J\x1b[H"); io::stdout().flush().map_err(io_error)?; Ok(null()) }
        "sleep" => { arity(name,&args,1,1)?; let seconds=number(name,&args[0],0)?; if !seconds.is_finite() || seconds<0.0 || seconds>86400.0 { return Err(JavserError::runtime("sleep() duration must be between 0 and 86400 seconds")); } std::thread::sleep(Duration::from_secs_f64(seconds)); Ok(null()) }
        "exit" => { arity(name,&args,0,1)?; let code=if args.is_empty(){0}else{integer(name,&args[0],0)?}; Err(JavserError::runtime(format!("JAVSER_EXIT:{code}"))) }
        "typeof" => { arity(name,&args,1,1)?; Ok(String(args[0].type_name().to_owned())) }
        "to_string" => { arity(name,&args,1,1)?; Ok(String(to_display_string(&args[0])?)) }
        "to_int" => { arity(name,&args,1,1)?; match &args[0] { Int(v)=>Ok(Int(*v)), Float(v) if v.is_finite() && *v>=i64::MIN as f64 && *v<=i64::MAX as f64=>Ok(Int(*v as i64)), String(v)=>v.trim().parse::<i64>().map(Int).map_err(|_|JavserError::runtime("to_int() could not parse the string")), _=>Err(JavserError::type_error("to_int() expects int, float, or numeric string")) } }
        "to_float" => { arity(name,&args,1,1)?; match &args[0] { Int(v)=>Ok(Float(*v as f64)), Float(v)=>Ok(Float(*v)), String(v)=>v.trim().parse::<f64>().map(Float).map_err(|_|JavserError::runtime("to_float() could not parse the string")), _=>Err(JavserError::type_error("to_float() expects int, float, or numeric string")) } }
        "to_bool" => { arity(name,&args,1,1)?; match &args[0] { Bool(v)=>Ok(Bool(*v)), String(v) if v=="true"=>Ok(Bool(true)), String(v) if v=="false"=>Ok(Bool(false)), Int(0)=>Ok(Bool(false)), Int(1)=>Ok(Bool(true)), _=>Err(JavserError::type_error("to_bool() accepts bool, 0, 1, \"true\", or \"false\"")) } }
        "len" => { arity(name,&args,1,1)?; let n=match &args[0] { String(v)=>v.chars().count(), Array(v)=>v.len(), List(v)=>v.len(), Object(v)=>v.len(), Map(v)=>v.len(), _=>return Err(JavserError::type_error("len() expects string or collection")) }; Ok(Int(n as i64)) }
        "upper"|"lower"|"trim" => { arity(name,&args,1,1)?; let s=string(name,&args[0],0)?; Ok(String(match name {"upper"=>s.to_uppercase(),"lower"=>s.to_lowercase(),_=>s.trim().to_owned()})) }
        "contains"|"starts_with"|"ends_with" => { arity(name,&args,2,2)?; let a=string(name,&args[0],0)?; let b=string(name,&args[1],1)?; Ok(Bool(match name {"contains"=>a.contains(b),"starts_with"=>a.starts_with(b),_=>a.ends_with(b)})) }
        "replace" => { arity(name,&args,3,3)?; Ok(String(string(name,&args[0],0)?.replace(string(name,&args[1],1)?,string(name,&args[2],2)?))) }
        "substring" => { arity(name,&args,3,3)?; let s=string(name,&args[0],0)?; let start=integer(name,&args[1],1)?; let end=integer(name,&args[2],2)?; let chars:Vec<char>=s.chars().collect(); if start<0 || end<start || end as usize>chars.len(){return Err(JavserError::runtime("substring() indices are out of range"));} Ok(String(chars[start as usize..end as usize].iter().collect())) }
        "abs" => { arity(name,&args,1,1)?; match args[0] { Int(v)=>v.checked_abs().map(Int).ok_or_else(||JavserError::runtime("abs() integer overflow")), Float(v)=>Ok(Float(v.abs())), _=>Err(JavserError::type_error("abs() expects a number")) } }
        "min"|"max" => { arity(name,&args,2,2)?; let a=number(name,&args[0],0)?; let b=number(name,&args[1],1)?; Ok(if name=="min"{if a<=b{args[0].clone()}else{args[1].clone()}}else if a>=b{args[0].clone()}else{args[1].clone()}) }
        "round"|"floor"|"ceil" => { arity(name,&args,1,1)?; let v=number(name,&args[0],0)?; let n=match name {"round"=>v.round(),"floor"=>v.floor(),_=>v.ceil()}; if !n.is_finite() || n<i64::MIN as f64 || n>i64::MAX as f64 {return Err(JavserError::runtime("numeric result is outside int range"));} Ok(Int(n as i64)) }
        "random" => { arity(name,&args,2,2)?; let a=integer(name,&args[0],0)?; let b=integer(name,&args[1],1)?; if a>b{return Err(JavserError::runtime("random() minimum cannot exceed maximum"));} let mut x=RANDOM_STATE.fetch_add(0x9e3779b97f4a7c15,Ordering::Relaxed) ^ SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64; x^=x>>12;x^=x<<25;x^=x>>27; let span=(b as i128-a as i128+1) as u128; Ok(Int((a as i128+(x as u128%span) as i128) as i64)) }
        "read_file" => { arity(name,&args,1,1)?; Ok(String(fs::read_to_string(string(name,&args[0],0)?).map_err(io_error)?)) }
        "write_file"|"append_file" => { arity(name,&args,2,2)?; let path=string(name,&args[0],0)?; let data=string(name,&args[1],1)?; if name=="write_file"{fs::write(path,data)}else{use std::io::Write;let mut f=fs::OpenOptions::new().create(true).append(true).open(path).map_err(io_error)?;f.write_all(data.as_bytes())}.map_err(io_error)?; Ok(null()) }
        "file_exists" => { arity(name,&args,1,1)?; Ok(Bool(Path::new(string(name,&args[0],0)?).is_file())) }
        "delete_file" => { arity(name,&args,1,1)?; fs::remove_file(string(name,&args[0],0)?).map_err(io_error)?; Ok(null()) }
        "get_env" => { arity(name,&args,1,1)?; let key=string(name,&args[0],0)?; Ok(String(std::env::var(key).unwrap_or_default())) }
        "current_time" => { arity(name,&args,0,0)?; let seconds=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|JavserError::runtime(e.to_string()))?.as_secs(); Ok(Int(seconds as i64)) }
        _ => Err(JavserError::with_kind(crate::error_handling::ErrorKind::Name,format!("Unknown built-in function '{name}'"))),
    }
}
fn io_error(error: io::Error) -> JavserError { JavserError::with_kind(crate::error_handling::ErrorKind::Io,error.to_string()) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structures::JavserValue::*;
    #[test] fn reports_builtin_names_and_return_types(){assert!(is_builtin("output"));assert_eq!(return_type("random"),Some("int"));assert!(!is_builtin("not_a_builtin"));}
    #[test] fn converts_primitives_and_inspects_types(){assert_eq!(call("to_int",vec![String("42".into())]).unwrap(),Int(42));assert_eq!(call("to_float",vec![Int(2)]).unwrap(),Float(2.0));assert_eq!(call("to_bool",vec![String("true".into())]).unwrap(),Bool(true));assert_eq!(call("typeof",vec![Null]).unwrap(),String("null".into()));}
    #[test] fn supports_string_utilities(){assert_eq!(call("len",vec![String("Javser".into())]).unwrap(),Int(6));assert_eq!(call("substring",vec![String("Javser".into()),Int(1),Int(4)]).unwrap(),String("avs".into()));assert_eq!(call("replace",vec![String("a-b".into()),String("-".into()),String("_".into())]).unwrap(),String("a_b".into()));}
    #[test] fn validates_arguments_and_ranges(){assert!(call("random",vec![Int(5),Int(1)]).is_err());assert!(call("len",vec![Int(1)]).is_err());assert!(call("substring",vec![String("abc".into()),Int(-1),Int(2)]).is_err());}
}
