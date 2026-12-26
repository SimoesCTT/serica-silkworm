//! Serica core: silkworm (Bombyx mori) sericulture engine.
//! Std only, zero dependencies. Environmental guidance only —
//! it does not diagnose disease; pebrine/flacherie confirmation needs
//! microscopic/laboratory examination.

#[cfg(feature = "jni")]
mod jni_bridge;
pub mod pro;

// ---------- Instar targets (standard sericulture practice) ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage { Instar1, Instar2, Instar3, Instar4, Instar5, Spinning }

impl Stage {
    pub fn from_u8(n: u8) -> Stage {
        match n { 1=>Stage::Instar1,2=>Stage::Instar2,3=>Stage::Instar3,4=>Stage::Instar4,6=>Stage::Spinning,_=>Stage::Instar5 }
    }
    pub fn name(&self) -> &'static str {
        match self { Stage::Instar1=>"Instar I",Stage::Instar2=>"Instar II",Stage::Instar3=>"Instar III",
            Stage::Instar4=>"Instar IV",Stage::Instar5=>"Instar V",Stage::Spinning=>"Spinning / mounting" }
    }
    /// (temp_lo, temp_hi, rh_lo, rh_hi)
    pub fn targets(&self) -> (f64,f64,f64,f64) {
        match self {
            Stage::Instar1 => (27.0,28.0,85.0,90.0),
            Stage::Instar2 => (26.5,27.5,83.0,87.0),
            Stage::Instar3 => (25.5,26.5,78.0,83.0),
            Stage::Instar4 => (24.5,25.5,73.0,78.0),
            Stage::Instar5 => (23.5,25.0,68.0,75.0),
            Stage::Spinning => (23.0,25.0,63.0,70.0),
        }
    }
    /// Typical cumulative day range from brushing (hatching), tropical bivoltine.
    pub fn day_range(&self) -> (u32,u32) {
        match self { Stage::Instar1=>(1,3),Stage::Instar2=>(4,6),Stage::Instar3=>(7,10),
            Stage::Instar4=>(11,15),Stage::Instar5=>(16,23),Stage::Spinning=>(24,28) }
    }
    pub fn stage_for_day(day: u32) -> Stage {
        match day { 0..=3=>Stage::Instar1,4..=6=>Stage::Instar2,7..=10=>Stage::Instar3,
            11..=15=>Stage::Instar4,16..=23=>Stage::Instar5,_=>Stage::Spinning }
    }
    /// Mulberry leaf kg/day per 10,000 larvae (indicative), feeds/day, bed area m2 per 10k.
    pub fn feeding(&self) -> (f64,u32,f64) {
        match self {
            Stage::Instar1=>(0.8,4,1.5),Stage::Instar2=>(2.5,4,3.0),Stage::Instar3=>(7.0,3,6.0),
            Stage::Instar4=>(18.0,3,12.0),Stage::Instar5=>(42.0,3,24.0),Stage::Spinning=>(0.0,0,24.0),
        }
    }
}

// ---------- Readings & psychrometrics ----------
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub temp_c: f64, pub rh: f64,
    pub co2_ppm: Option<f64>, pub ammonia_ppm: Option<f64>,
    pub leaf_moisture_pct: Option<f64>, pub light_lux: Option<f64>,
}
impl Reading {
    pub fn new(temp_c: f64, rh: f64) -> Reading {
        Reading { temp_c, rh: rh.clamp(0.0,100.0), co2_ppm:None, ammonia_ppm:None, leaf_moisture_pct:None, light_lux:None }
    }
    pub fn valid(&self) -> bool { self.temp_c.is_finite() && (-10.0..=50.0).contains(&self.temp_c) && (0.0..=100.0).contains(&self.rh) }
}
pub fn saturation_vapour_pressure_hpa(t: f64) -> f64 { 6.112 * (17.67*t/(t+243.5)).exp() } // Magnus
pub fn dew_point_c(t: f64, rh: f64) -> f64 {
    let a = (rh.max(0.1)/100.0).ln() + 17.67*t/(243.5+t);
    243.5*a/(17.67-a)
}
pub fn absolute_humidity_g_m3(t: f64, rh: f64) -> f64 {
    216.7 * (rh/100.0 * saturation_vapour_pressure_hpa(t)) / (273.15+t)
}
pub fn vapour_pressure_deficit_kpa(t: f64, rh: f64) -> f64 {
    saturation_vapour_pressure_hpa(t)/10.0 * (1.0-rh/100.0)
}
pub fn wet_bulb_c(t: f64, rh: f64) -> f64 { // Stull 2011
    t*(0.151977*(rh+8.313659).sqrt()).atan() + (t+rh).atan() - (rh-1.676331).atan()
        + 0.00391838*rh.powf(1.5)*(0.023101*rh).atan() - 4.686035
}
pub fn enthalpy_kj_kg(t: f64, rh: f64) -> f64 {
    let w = 0.62198 * (rh/100.0*saturation_vapour_pressure_hpa(t))
        / (1013.25 - rh/100.0*saturation_vapour_pressure_hpa(t));
    1.006*t + w*(2501.0+1.86*t)
}

// ---------- Health scoring ----------
fn band_penalty(v: f64, lo: f64, hi: f64, per_unit: f64) -> f64 {
    if v < lo { (lo-v)*per_unit } else if v > hi { (v-hi)*per_unit } else { 0.0 }
}
#[derive(Clone, Debug)]
pub struct Assessment {
    pub score: f64, pub grade: &'static str,
    pub temp_dev: f64, pub rh_dev: f64,
    pub dew_point: f64, pub abs_humidity: f64, pub vpd_kpa: f64, pub wet_bulb: f64, pub enthalpy: f64,
    pub muscardine_risk: f64, pub flacherie_risk: f64, pub bacterial_risk: f64, pub gas_risk: f64,
    pub recommendations: Vec<String>,
}
pub fn assess(stage: Stage, r: &Reading) -> Assessment {
    let (tlo,thi,rlo,rhi) = stage.targets();
    let temp_dev = if r.temp_c<tlo {r.temp_c-tlo} else if r.temp_c>thi {r.temp_c-thi} else {0.0};
    let rh_dev = if r.rh<rlo {r.rh-rlo} else if r.rh>rhi {r.rh-rhi} else {0.0};
    let mut score = 100.0;
    score -= band_penalty(r.temp_c,tlo,thi,9.0);
    score -= band_penalty(r.rh,rlo,rhi,1.6);
    if let Some(co2)=r.co2_ppm { if co2>1500.0 { score -= ((co2-1500.0)/500.0).min(15.0); } }
    if let Some(nh3)=r.ammonia_ppm { if nh3>10.0 { score -= ((nh3-10.0)*1.2).min(20.0); } }
    if let Some(lm)=r.leaf_moisture_pct { score -= band_penalty(lm,68.0,78.0,0.8); }
    if let Some(lux)=r.light_lux { if lux>800.0 { score -= 4.0; } } // larvae prefer dim diffuse light
    score = score.clamp(0.0,100.0);
    let grade = if score>=90.0 {"Excellent"} else if score>=75.0 {"Good"} else if score>=55.0 {"Stressed"}
        else if score>=35.0 {"Poor"} else {"Critical"};
    // Environmental disease-risk indices 0..100 (not diagnoses)
    let muscardine = ((r.rh-80.0).max(0.0)*3.0 + (24.0-r.temp_c).max(0.0)*6.0).clamp(0.0,100.0);
    let flacherie = ((r.temp_c-28.0).max(0.0)*14.0 + (r.rh-85.0).max(0.0)*2.5
        + (65.0-r.rh).max(0.0)*1.2).clamp(0.0,100.0);
    let bacterial = ((r.rh-82.0).max(0.0)*2.8 + (r.temp_c-27.0).max(0.0)*8.0).clamp(0.0,100.0);
    let mut gas = 0.0;
    if let Some(c)=r.co2_ppm { gas += ((c-1000.0)/40.0).clamp(0.0,60.0); }
    if let Some(a)=r.ammonia_ppm { gas += (a*2.5).clamp(0.0,60.0); }
    let gas = gas.clamp(0.0,100.0);
    let mut rec: Vec<(u8,String)> = Vec::new();
    if r.temp_c > thi+1.5 { rec.push((1,format!("Cool the rearing room now: {:.1}C is above the {} ceiling of {:.1}C. Ventilate/shade; wet curtains only if RH allows.",r.temp_c,stage.name(),thi))); }
    else if r.temp_c > thi { rec.push((3,format!("Slightly warm for {}: increase ventilation gently toward {:.1}-{:.1}C.",stage.name(),tlo,thi))); }
    if r.temp_c < tlo-1.5 { rec.push((1,format!("Heat the room: {:.1}C is below the {} floor of {:.1}C; cold larvae stop feeding and moult unevenly.",r.temp_c,stage.name(),tlo))); }
    else if r.temp_c < tlo { rec.push((3,format!("Slightly cool for {}: reduce draughts, aim {:.1}-{:.1}C.",stage.name(),tlo,thi))); }
    if r.rh > rhi+8.0 { rec.push((1,format!("RH {:.0}% is far above the {} band {:.0}-{:.0}%: ventilate, thin the bed, remove wet litter; muscardine/bacterial risk rises.",r.rh,stage.name(),rlo,rhi))); }
    else if r.rh > rhi { rec.push((3,format!("RH a little high for {}: brief ventilation toward {:.0}-{:.0}%.",stage.name(),rlo,rhi))); }
    if r.rh < rlo-10.0 { rec.push((2,format!("Air too dry ({:.0}% RH) for {}: humidify / wet floor, serve fresher leaf; dry air desiccates young larvae.",r.rh,stage.name()))); }
    else if r.rh < rlo { rec.push((4,format!("RH slightly low for {}: light humidification toward {:.0}-{:.0}%.",stage.name(),rlo,rhi))); }
    if let Some(a)=r.ammonia_ppm { if a>10.0 { rec.push((1,format!("Ammonia {:.0} ppm: clean litter and ventilate immediately; gas from fermenting litter poisons larvae.",a))); } }
    if let Some(c)=r.co2_ppm { if c>1800.0 { rec.push((2,format!("CO2 {:.0} ppm is stale air: ventilate the room.",c))); } }
    if let Some(lm)=r.leaf_moisture_pct { if lm<65.0 { rec.push((2,"Leaf is dry: harvest morning/evening, store cool and covered, do not feed wilted leaf.".into())); }
        if lm>80.0 { rec.push((2,"Leaf is wet: shake/wipe surface water before feeding; wet leaf invites disease.".into())); } }
    if muscardine>=50.0 { rec.push((2,"Muscardine-favouring conditions (cool + saturated air): dry the bed, dust lime per local practice, remove any hardened mummified larvae.".into())); }
    if flacherie>=50.0 { rec.push((2,"Flacherie-favouring conditions (heat/humidity stress): stabilise climate, avoid overcrowding, remove flaccid larvae promptly.".into())); }
    if rec.is_empty() { rec.push((9,format!("Conditions are inside the {} band. Keep the routine: feed on schedule, clean litter, watch for moult.",stage.name()))); }
    rec.sort_by_key(|x|x.0);
    Assessment { score, grade, temp_dev, rh_dev,
        dew_point: dew_point_c(r.temp_c,r.rh), abs_humidity: absolute_humidity_g_m3(r.temp_c,r.rh),
        vpd_kpa: vapour_pressure_deficit_kpa(r.temp_c,r.rh), wet_bulb: wet_bulb_c(r.temp_c,r.rh),
        enthalpy: enthalpy_kj_kg(r.temp_c,r.rh),
        muscardine_risk: muscardine, flacherie_risk: flacherie, bacterial_risk: bacterial, gas_risk: gas,
        recommendations: rec.into_iter().map(|x|x.1).collect() }
}

// ---------- PID climate controller (heater / fan / humidifier duties) ----------
#[derive(Clone, Debug)]
pub struct Pid { pub kp:f64, pub ki:f64, pub kd:f64, integral:f64, prev_err:Option<f64> }
impl Pid {
    pub fn new(kp:f64,ki:f64,kd:f64)->Pid{ Pid{kp,ki,kd,integral:0.0,prev_err:None} }
    /// Output clamped -100..100 (negative = cooling/venting, positive = heating).
    pub fn step(&mut self, setpoint:f64, measured:f64, dt_s:f64)->f64{
        let err = setpoint-measured;
        let deriv = self.prev_err.map(|p| if dt_s>0.0 {(err-p)/dt_s} else {0.0}).unwrap_or(0.0);
        let tentative = self.kp*err + self.ki*(self.integral+err*dt_s) + self.kd*deriv;
        if tentative.abs() < 100.0 || (tentative>100.0 && err<0.0) || (tentative< -100.0 && err>0.0) {
            self.integral += err*dt_s; // anti-windup: only integrate when not saturated against error
        }
        self.prev_err = Some(err);
        (self.kp*err + self.ki*self.integral + self.kd*deriv).clamp(-100.0,100.0)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Actuators { pub heater_pct:f64, pub fan_pct:f64, pub humidifier_pct:f64, pub dehumidify_pct:f64 }
pub fn actuators(stage:Stage, r:&Reading, temp_pid:&mut Pid, rh_pid:&mut Pid, dt_s:f64)->Actuators{
    let (tlo,thi,rlo,rhi)=stage.targets();
    let t_out = temp_pid.step((tlo+thi)/2.0, r.temp_c, dt_s);
    let h_out = rh_pid.step((rlo+rhi)/2.0, r.rh, dt_s);
    Actuators {
        heater_pct: t_out.max(0.0), fan_pct: (-t_out).max(0.0).max((-h_out).max(0.0)*0.7),
        humidifier_pct: h_out.max(0.0), dehumidify_pct: (-h_out).max(0.0),
    }
}

// ---------- Series analytics ----------
#[derive(Clone, Debug, Default)]
pub struct SeriesStats {
    pub n: usize, pub temp_mean:f64, pub temp_min:f64, pub temp_max:f64, pub temp_sd:f64,
    pub rh_mean:f64, pub rh_min:f64, pub rh_max:f64, pub rh_sd:f64,
    pub temp_slope_per_reading:f64, pub rh_slope_per_reading:f64,
    pub mean_score:f64, pub stress_degree_hours:f64, pub pct_in_band:f64,
}
fn mean_sd(v:&[f64])->(f64,f64){ if v.is_empty(){return (0.0,0.0);} let m=v.iter().sum::<f64>()/v.len() as f64;
    (m,(v.iter().map(|x|(x-m)*(x-m)).sum::<f64>()/v.len() as f64).sqrt()) }
fn slope(v:&[f64])->f64{ let n=v.len() as f64; if v.len()<2 {return 0.0;}
    let xm=(n-1.0)/2.0; let ym=v.iter().sum::<f64>()/n;
    let num: f64=v.iter().enumerate().map(|(i,y)|(i as f64-xm)*(y-ym)).sum();
    let den: f64=(0..v.len()).map(|i|(i as f64-xm).powi(2)).sum();
    if den==0.0 {0.0} else {num/den} }
/// interval_hours = hours between readings (for stress degree-hours).
pub fn series_stats(stage:Stage, readings:&[Reading], interval_hours:f64)->SeriesStats{
    if readings.is_empty(){ return SeriesStats::default(); }
    let temps:Vec<f64>=readings.iter().map(|r|r.temp_c).collect();
    let rhs:Vec<f64>=readings.iter().map(|r|r.rh).collect();
    let (tm,tsd)=mean_sd(&temps); let (rm,rsd)=mean_sd(&rhs);
    let (tlo,thi,rlo,rhi)=stage.targets();
    let mut stress=0.0; let mut in_band=0usize; let mut score_sum=0.0;
    for r in readings {
        let td = if r.temp_c<tlo {tlo-r.temp_c} else if r.temp_c>thi {r.temp_c-thi} else {0.0};
        let rd = if r.rh<rlo {(rlo-r.rh)/10.0} else if r.rh>rhi {(r.rh-rhi)/10.0} else {0.0};
        stress += (td+rd)*interval_hours;
        if td==0.0 && rd==0.0 { in_band+=1; }
        score_sum += assess(stage,r).score;
    }
    SeriesStats { n:readings.len(), temp_mean:tm,
        temp_min:temps.iter().cloned().fold(f64::INFINITY,f64::min),
        temp_max:temps.iter().cloned().fold(f64::NEG_INFINITY,f64::max), temp_sd:tsd,
        rh_mean:rm, rh_min:rhs.iter().cloned().fold(f64::INFINITY,f64::min),
        rh_max:rhs.iter().cloned().fold(f64::NEG_INFINITY,f64::max), rh_sd:rsd,
        temp_slope_per_reading:slope(&temps), rh_slope_per_reading:slope(&rhs),
        mean_score:score_sum/readings.len() as f64, stress_degree_hours:stress,
        pct_in_band:100.0*in_band as f64/readings.len() as f64 }
}
/// Indices whose temp or RH is >2.5 SD from the mean (sensor glitch / event flag).
pub fn anomalies(readings:&[Reading])->Vec<usize>{
    let temps:Vec<f64>=readings.iter().map(|r|r.temp_c).collect();
    let rhs:Vec<f64>=readings.iter().map(|r|r.rh).collect();
    let (tm,tsd)=mean_sd(&temps); let (rm,rsd)=mean_sd(&rhs);
    readings.iter().enumerate().filter(|(_,r)|
        (tsd>0.0 && (r.temp_c-tm).abs()>2.5*tsd) || (rsd>0.0 && (r.rh-rm).abs()>2.5*rsd)
    ).map(|(i,_)|i).collect()
}

// ---------- Yield forecast ----------
#[derive(Clone, Debug)]
pub struct YieldForecast {
    pub larvae:u32, pub survival_pct:f64, pub expected_cocoons:f64,
    pub cocoon_weight_g:f64, pub shell_ratio_pct:f64,
    pub fresh_cocoon_kg:f64, pub raw_silk_kg:f64, pub revenue:f64,
}
/// mean_score 0..100 from climate history; price_per_kg fresh cocoons (any currency).
pub fn yield_forecast(larvae:u32, mean_score:f64, price_per_kg:f64)->YieldForecast{
    let s = mean_score.clamp(0.0,100.0);
    let survival = (55.0 + 0.42*s).min(97.0);               // 55% at score 0 -> 97% at 100
    let cocoon_g = 1.15 + 0.0075*s;                          // 1.15g -> 1.90g
    let shell = 15.0 + 0.07*s;                               // 15% -> 22%
    let cocoons = larvae as f64 * survival/100.0;
    let fresh_kg = cocoons*cocoon_g/1000.0;
    let silk_kg = fresh_kg*shell/100.0*0.72;                  // reeling recovery factor
    YieldForecast { larvae, survival_pct:survival, expected_cocoons:cocoons,
        cocoon_weight_g:cocoon_g, shell_ratio_pct:shell,
        fresh_cocoon_kg:fresh_kg, raw_silk_kg:silk_kg, revenue:fresh_kg*price_per_kg }
}

// ---------- CSV ----------
pub fn parse_csv(text:&str)->Result<Vec<Reading>,String>{
    let mut out=Vec::new();
    for (i,line) in text.lines().enumerate() {
        let line=line.trim(); if line.is_empty() { continue; }
        let cols:Vec<&str>=line.split(',').map(|c|c.trim()).collect();
        if i==0 && cols[0].eq_ignore_ascii_case("temp_c") { continue; }
        if cols.len()<2 { return Err(format!("line {}: need at least temp_c,rh",i+1)); }
        let t: f64=cols[0].parse().map_err(|_|format!("line {}: bad temp",i+1))?;
        let rh: f64=cols[1].parse().map_err(|_|format!("line {}: bad rh",i+1))?;
        let opt=|j:usize| cols.get(j).and_then(|c| if c.is_empty(){None}else{c.parse().ok()});
        let mut r=Reading::new(t,rh);
        r.co2_ppm=opt(2); r.ammonia_ppm=opt(3); r.leaf_moisture_pct=opt(4); r.light_lux=opt(5);
        if !r.valid() { return Err(format!("line {}: reading out of range",i+1)); }
        out.push(r);
    }
    Ok(out)
}
pub fn to_csv(readings:&[Reading])->String{
    let mut s=String::from("temp_c,rh,co2_ppm,ammonia_ppm,leaf_moisture_pct,light_lux\n");
    for r in readings {
        let f=|o:Option<f64>| o.map(|v|format!("{:.1}",v)).unwrap_or_default();
        s+=&format!("{:.2},{:.1},{},{},{},{}\n",r.temp_c,r.rh,f(r.co2_ppm),f(r.ammonia_ppm),f(r.leaf_moisture_pct),f(r.light_lux));
    } s
}

// ---------- Report ----------
pub fn report(stage:Stage, r:&Reading, larvae:u32, price_per_kg:f64)->String{
    let a=assess(stage,r);
    let (tlo,thi,rlo,rhi)=stage.targets();
    let (leaf,feeds,area)=stage.feeding();
    let y=yield_forecast(larvae,a.score,price_per_kg);
    let mut s=String::new();
    s+=&format!("SERICA — {} (target {:.1}-{:.1}C, {:.0}-{:.0}% RH)\n",stage.name(),tlo,thi,rlo,rhi);
    s+=&format!("Now: {:.1}C, {:.0}% RH  |  Health score {:.0}/100 ({})\n",r.temp_c,r.rh,a.score,a.grade);
    s+=&format!("Dew point {:.1}C | wet bulb {:.1}C | absolute humidity {:.1} g/m3 | VPD {:.2} kPa | enthalpy {:.1} kJ/kg\n",
        a.dew_point,a.wet_bulb,a.abs_humidity,a.vpd_kpa,a.enthalpy);
    s+=&format!("Risk indices (environmental, not diagnosis): muscardine {:.0}, flacherie {:.0}, bacterial {:.0}, gas {:.0} /100\n",
        a.muscardine_risk,a.flacherie_risk,a.bacterial_risk,a.gas_risk);
    if leaf>0.0 { s+=&format!("Feeding: ~{:.1} kg mulberry/day for {} larvae, {} feeds/day, bed ~{:.1} m2\n",
        leaf*larvae as f64/10000.0,larvae,feeds,area*larvae as f64/10000.0); }
    s+=&format!("Forecast at this climate: survival {:.0}%, ~{:.0} cocoons, {:.2} kg fresh, ~{:.2} kg raw silk, revenue {:.2} at {:.2}/kg\n",
        y.survival_pct,y.expected_cocoons,y.fresh_cocoon_kg,y.raw_silk_kg,y.revenue,price_per_kg);
    s+="Actions:\n";
    for rec in &a.recommendations { s+=&format!(" - {}\n",rec); }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn targets_cool_and_dry_with_age(){
        let (t1,_,r1,_)=Stage::Instar1.targets(); let (t5,_,r5,_)=Stage::Instar5.targets();
        assert!(t1>t5 && r1>r5);
    }
    #[test] fn perfect_conditions_score_high(){
        let a=assess(Stage::Instar3,&Reading::new(26.0,80.0));
        assert!(a.score>=95.0,"{}",a.score); assert_eq!(a.grade,"Excellent");
    }
    #[test] fn heatwave_scores_low_and_advises_cooling(){
        let a=assess(Stage::Instar5,&Reading::new(34.0,95.0));
        assert!(a.score<35.0); assert!(a.recommendations[0].contains("Cool"));
        assert!(a.flacherie_risk>50.0);
    }
    #[test] fn cold_saturated_muscardine_risk(){
        let a=assess(Stage::Instar4,&Reading::new(20.0,96.0));
        assert!(a.muscardine_risk>=50.0);
    }
    #[test] fn psychrometrics_sane(){
        assert!((dew_point_c(25.0,100.0)-25.0).abs()<0.2);
        assert!(absolute_humidity_g_m3(25.0,50.0)>10.0 && absolute_humidity_g_m3(25.0,50.0)<13.0);
        assert!(vapour_pressure_deficit_kpa(25.0,100.0).abs()<0.01);
        assert!(wet_bulb_c(30.0,50.0)<30.0 && wet_bulb_c(30.0,50.0)>20.0);
    }
    #[test] fn pid_drives_heater_then_settles(){
        let mut tp=Pid::new(18.0,0.02,2.0); let mut hp=Pid::new(2.0,0.005,0.0);
        let cold=actuators(Stage::Instar1,&Reading::new(22.0,60.0),&mut tp,&mut hp,60.0);
        assert!(cold.heater_pct>50.0 && cold.humidifier_pct>0.0);
        let hot=actuators(Stage::Instar1,&Reading::new(32.0,98.0),&mut tp,&mut hp,60.0);
        assert!(hot.fan_pct>0.0 && hot.heater_pct==0.0);
    }
    #[test] fn pid_anti_windup_recovers(){
        let mut p=Pid::new(10.0,1.0,0.0);
        for _ in 0..100 { p.step(27.0,10.0,60.0); }
        let out=p.step(27.0,27.0,60.0);
        assert!(out.abs()<100.0,"windup out={}",out);
    }
    #[test] fn series_stats_and_stress(){
        let rs:Vec<Reading>=(0..24).map(|i|Reading::new(25.0+i as f64*0.1,75.0)).collect();
        let st=series_stats(Stage::Instar4,&rs,1.0);
        assert_eq!(st.n,24); assert!(st.temp_slope_per_reading>0.09);
        assert!(st.stress_degree_hours>0.0); assert!(st.pct_in_band<100.0);
    }
    #[test] fn anomaly_flags_spike(){
        let mut rs:Vec<Reading>=(0..30).map(|_|Reading::new(25.0,75.0)).collect();
        rs[17]=Reading::new(39.0,75.0);
        assert!(anomalies(&rs).contains(&17));
    }
    #[test] fn yield_scales_with_climate(){
        let good=yield_forecast(20000,95.0,8.0); let bad=yield_forecast(20000,30.0,8.0);
        assert!(good.fresh_cocoon_kg>bad.fresh_cocoon_kg*1.5);
        assert!(good.survival_pct>90.0 && bad.survival_pct<75.0);
        assert!((good.revenue-good.fresh_cocoon_kg*8.0).abs()<0.01);
    }
    #[test] fn csv_round_trip(){
        let mut r=Reading::new(26.5,82.0); r.co2_ppm=Some(900.0);
        let parsed=parse_csv(&to_csv(&[r])).unwrap();
        assert_eq!(parsed.len(),1); assert_eq!(parsed[0].co2_ppm,Some(900.0));
        assert!(parse_csv("temp_c,rh\n99,50").is_err());
    }
    #[test] fn lifecycle_mapping(){
        assert_eq!(Stage::stage_for_day(2),Stage::Instar1);
        assert_eq!(Stage::stage_for_day(20),Stage::Instar5);
        assert_eq!(Stage::stage_for_day(26),Stage::Spinning);
        assert!(Stage::Instar5.feeding().0>Stage::Instar1.feeding().0*10.0);
    }
    #[test] fn report_contains_key_sections(){
        let s=report(Stage::Instar5,&Reading::new(24.5,72.0),20000,8.0);
        assert!(s.contains("Health score")&&s.contains("Forecast")&&s.contains("Actions"));
    }
    #[test] fn gas_risk_from_ammonia(){
        let mut r=Reading::new(25.0,75.0); r.ammonia_ppm=Some(30.0);
        let a=assess(Stage::Instar4,&r);
        assert!(a.gas_risk>50.0); assert!(a.recommendations.iter().any(|x|x.contains("Ammonia")));
    }
}
