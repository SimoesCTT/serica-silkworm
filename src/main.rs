use serica_core::*;
use std::env;
use std::fs;
use std::process::exit;

fn usage() {
    eprintln!("Serica 1.0.0 — silkworm sericulture monitor (offline, Rust)\n\
Usage:\n  serica analyze --stage 5 --temp 24.5 --rh 72 [--co2 900] [--nh3 4] [--leaf 72] [--lux 200] [--larvae 20000] [--price 8]\n\
  serica series --stage 4 --csv readings.csv [--interval-hours 1]\n\
  serica plan --day 18 [--larvae 20000]\n\
  serica unlock CODE\n\
Stages: 1-5 instars, 6 spinning. Free: 1 batch. Pro US$9/month: unlimited batches, full history, export.");
}
fn arg(args:&[String],name:&str)->Option<String>{
    args.windows(2).find(|w|w[0]==name).map(|w|w[1].clone())
}
fn num(args:&[String],name:&str,d:f64)->f64{ arg(args,name).and_then(|v|v.parse().ok()).unwrap_or(d) }
fn opt(args:&[String],name:&str)->Option<f64>{ arg(args,name).and_then(|v|v.parse().ok()) }

fn main(){
    let args:Vec<String>=env::args().collect();
    match args.get(1).map(|s|s.as_str()){
        Some("analyze")=>{
            let stage=Stage::from_u8(num(&args,"--stage",5.0) as u8);
            let mut r=Reading::new(num(&args,"--temp",25.0),num(&args,"--rh",75.0));
            r.co2_ppm=opt(&args,"--co2"); r.ammonia_ppm=opt(&args,"--nh3");
            r.leaf_moisture_pct=opt(&args,"--leaf"); r.light_lux=opt(&args,"--lux");
            if !r.valid(){ eprintln!("reading out of range"); exit(2); }
            print!("{}",report(stage,&r,num(&args,"--larvae",20000.0) as u32,num(&args,"--price",8.0)));
            let mut tp=Pid::new(18.0,0.02,2.0); let mut hp=Pid::new(2.0,0.005,0.0);
            let a=actuators(stage,&r,&mut tp,&mut hp,60.0);
            println!("Actuator duties: heater {:.0}% | fan {:.0}% | humidifier {:.0}% | dehumidify {:.0}%",
                a.heater_pct,a.fan_pct,a.humidifier_pct,a.dehumidify_pct);
        }
        Some("series")=>{
            let stage=Stage::from_u8(num(&args,"--stage",5.0) as u8);
            let path=arg(&args,"--csv").unwrap_or_else(||{usage();exit(2)});
            let text=fs::read_to_string(&path).unwrap_or_else(|e|{eprintln!("{}",e);exit(2)});
            let readings=parse_csv(&text).unwrap_or_else(|e|{eprintln!("{}",e);exit(2)});
            let st=series_stats(stage,&readings,num(&args,"--interval-hours",1.0));
            println!("{} readings | temp {:.1}±{:.1}C ({:.1}-{:.1}) slope {:+.3}/reading | RH {:.0}±{:.0}% ({:.0}-{:.0}) slope {:+.3}",
                st.n,st.temp_mean,st.temp_sd,st.temp_min,st.temp_max,st.temp_slope_per_reading,
                st.rh_mean,st.rh_sd,st.rh_min,st.rh_max,st.rh_slope_per_reading);
            println!("Mean health {:.0}/100 | in-band {:.0}% | stress {:.1} degree-hours | anomalies at {:?}",
                st.mean_score,st.pct_in_band,st.stress_degree_hours,anomalies(&readings));
            if let Some(last)=readings.last(){ print!("{}",report(stage,last,20000,8.0)); }
        }
        Some("plan")=>{
            let day=num(&args,"--day",1.0) as u32;
            let larvae=num(&args,"--larvae",20000.0);
            for d in day..=28 {
                let s=Stage::stage_for_day(d); let (tlo,thi,rlo,rhi)=s.targets(); let (leaf,feeds,area)=s.feeding();
                println!("Day {:2} {:18} {:.1}-{:.1}C {:.0}-{:.0}%RH  leaf {:5.1} kg  {} feeds  bed {:.1} m2",
                    d,s.name(),tlo,thi,rlo,rhi,leaf*larvae/10000.0,feeds,area*larvae/10000.0);
            }
        }
        Some("unlock")=>{
            let code=args.get(2).cloned().unwrap_or_default();
            // month from system date via env override for testing, else ask user format in code
            let month=env::var("SERICA_YYYYMM").unwrap_or_else(|_|{
                code.split('-').nth(1).unwrap_or("").to_string()});
            if pro::verify_pro(&code,&month){ println!("Pro unlocked for {}.",month); }
            else { eprintln!("Invalid or expired code. Pro is US$9/month — email {} to subscribe.",pro::SUPPORT_EMAIL); exit(3); }
        }
        _=>{ usage(); exit(2); }
    }
}
