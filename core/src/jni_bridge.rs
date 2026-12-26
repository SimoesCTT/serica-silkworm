use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use crate::{report, Stage, Reading, pro};

fn jstr(env:&mut JNIEnv, s:&JString)->String{ env.get_string(s).map(|v|v.into()).unwrap_or_default() }
fn out(env:&mut JNIEnv, s:String)->jstring{
    env.new_string(s).map(|v|v.into_raw()).unwrap_or(std::ptr::null_mut())
}
/// args: "stage,temp,rh,co2,nh3,leaf,lux,larvae,price" (empty = none)
#[no_mangle]
pub extern "system" fn Java_com_simoesctt_serica_RustCore_nativeAnalyze(
    mut env:JNIEnv,_c:JClass,args:JString)->jstring{
    let a=jstr(&mut env,&args);
    let p:Vec<&str>=a.split(',').collect();
    let num=|i:usize,d:f64| p.get(i).and_then(|v|v.trim().parse().ok()).unwrap_or(d);
    let opt=|i:usize| p.get(i).and_then(|v|{let v=v.trim(); if v.is_empty(){None}else{v.parse().ok()}});
    let stage=Stage::from_u8(num(0,5.0) as u8);
    let mut r=Reading::new(num(1,25.0),num(2,75.0));
    r.co2_ppm=opt(3); r.ammonia_ppm=opt(4); r.leaf_moisture_pct=opt(5); r.light_lux=opt(6);
    out(&mut env, report(stage,&r,num(7,20000.0) as u32,num(8,8.0)))
}
#[no_mangle]
pub extern "system" fn Java_com_simoesctt_serica_RustCore_nativeVerifyPro(
    mut env:JNIEnv,_c:JClass,code:JString,month:JString)->jstring{
    let ok=pro::verify_pro(&jstr(&mut env,&code),&jstr(&mut env,&month));
    out(&mut env, if ok {"OK".into()} else {"INVALID".into()})
}
#[no_mangle]
pub extern "system" fn Java_com_simoesctt_serica_RustCore_nativeVersion(
    mut env:JNIEnv,_c:JClass)->jstring{ out(&mut env,"Serica core 1.0.0 (Rust, std only)".into()) }
