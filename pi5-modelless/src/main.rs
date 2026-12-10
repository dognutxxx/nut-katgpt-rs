mod edge;
use std::{fs::{self, OpenOptions}, io::{self, Write}, time::{Instant, Duration}, thread};

const NAMES: [&str; 4] = ["Cooling", "Ventilation", "Dehumidify", "Maintain"];
#[derive(Clone, Copy, Debug)]
struct State { temp: f64, rh: f64, co2: f64, voc: f64, hr: f64 }

impl State {
    fn signals(self) -> [f64; 3] {
        [((self.temp-24.0)/5.0).clamp(0.0,1.0),
         ((self.rh-45.0)/30.0).clamp(0.0,1.0),
         ((self.co2-400.0)/1000.0).clamp(0.0,1.0)]
    }
    fn valid(self) -> bool {
        [self.temp,self.rh,self.co2,self.voc,self.hr].iter().all(|x| x.is_finite())
            && (0.0..=100.0).contains(&self.rh) && self.co2>=0.0 && self.voc>=0.0 && self.hr>0.0
    }
    fn loss(self) -> f64 { self.signals().iter().sum::<f64>()/3.0 }
}
fn scores(s: State) -> [f64;4] {
    let [h,m,a]=s.signals();
    [0.9*h+0.1*m,0.9*a+0.1*h,0.9*m,1.0-h.max(m).max(a)]
}
fn context(s: State) -> usize {
    let [h,m,a]=s.signals();
    usize::from(h>=0.5)+2*usize::from(m>=0.5)+4*usize::from(a>=0.5)
}
#[derive(Clone, Copy, Default)]
struct Arm { n: u64, sum: f64 }
type Memory = [[Arm;4];8];

fn choose(arms: &[Arm;4], prior: [f64;4]) -> usize {
    let total: u64=arms.iter().map(|a|a.n).sum();
    let score=|i:usize| {
        let a=arms[i];
        if a.n==0 { f64::INFINITY } else {
            a.sum/a.n as f64 + (2.0*(total.max(1) as f64).ln()/a.n as f64).sqrt()
        }
    };
    (0..4).max_by(|&i,&j|score(i).total_cmp(&score(j)).then_with(||prior[i].total_cmp(&prior[j]))).unwrap()
}
// Synthetic environment only. Never sends commands to hardware.
fn simulate(s: State, action: usize) -> State {
    let effects=[(-0.8,-1.0,0.0),(-0.1,-0.4,-130.0),(0.1,-4.0,0.0),(0.0,0.0,0.0)];
    let (t,h,c)=effects[action];
    State {temp:s.temp+t+0.08,rh:(s.rh+h+0.2).clamp(0.0,100.0),co2:(s.co2+c+15.0).max(400.0),..s}
}
fn reward(before:State,after:State,action:usize)->f64 {
    let cost=[0.035,0.015,0.025,0.0][action];
    (0.5+2.0*(before.loss()-after.loss())-cost).clamp(0.0,1.0)
}
fn load()->io::Result<Memory>{
    let mut m=Memory::default();
    let data=match fs::read_to_string("memory.csv"){
        Ok(s)=>s,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(m),Err(e)=>return Err(e)
    };
    let bad=||io::Error::new(io::ErrorKind::InvalidData,"Invalid memory.csv");
    let mut seen=[[false;4];8];
    for line in data.lines(){
        let p:Vec<_>=line.split(',').collect();
        if p.len()!=4{return Err(bad());}
        let c:usize=p[0].parse().map_err(|_|bad())?;
        let a:usize=p[1].parse().map_err(|_|bad())?;
        let n:u64=p[2].parse().map_err(|_|bad())?;
        let sum:f64=p[3].parse().map_err(|_|bad())?;
        if c>=8||a>=4||!sum.is_finite()||sum<0.0||sum>n as f64||seen[c][a]{return Err(bad());}
        seen[c][a]=true;
        m[c][a]=Arm{n,sum};
    }
    Ok(m)
}
fn save(m:&Memory)->io::Result<()>{
    let mut f=fs::File::create("memory.tmp")?;
    for (c,arms) in m.iter().enumerate(){for (a,x) in arms.iter().enumerate(){writeln!(f,"{c},{a},{},{}",x.n,x.sum)?;}}
    f.sync_all()?;
    fs::rename("memory.tmp","memory.csv")
}
fn main()->io::Result<()>{
    let args:Vec<String>=std::env::args().collect();
    let fast=args.iter().any(|a|a=="--fast");
    let steps=args.iter().position(|a|a=="--steps").and_then(|i|args.get(i+1)).and_then(|s|s.parse::<usize>().ok()).unwrap_or(100);
    let mut mem=load()?;
    if args.iter().any(|a|a=="--shadow") { return edge::shadow(&mem); }
    let mut log=OpenOptions::new().create(true).append(true).open("trajectory.csv")?;
    if log.metadata()?.len()==0 {writeln!(log,"step,context,temp,rh,co2,voc,hr,action,next_temp,next_rh,next_co2,reward,decision_us")?;}
    let mut s=State{temp:28.0,rh:65.0,co2:1100.0,voc:120.0,hr:68.0};
    println!("Modelless AI v1.0 research | SIMULATION ONLY | no hardware output");
    for step in 0..steps {
        // 50 synthetic readings, nominally 10 Hz. Real sensors must replace this source.
        for tick in 0..50 {
            s.temp+=0.002; s.rh=(s.rh+0.003).min(100.0); s.co2+=0.4;
            s.hr=68.0+((step*50+tick) as f64/80.0).sin()*5.0;
            if !fast {thread::sleep(Duration::from_millis(100));}
        }
        if !s.valid(){return Err(io::Error::new(io::ErrorKind::InvalidData,"Invalid state"));}
        let timer=Instant::now();
        let c=context(s);
        let a=choose(&mem[c],scores(s));
        let us=timer.elapsed().as_micros();
        let next=simulate(s,a);
        let r=reward(s,next,a);
        let arm=&mut mem[c][a];
        arm.n+=1; arm.sum+=r;
        println!("step={step} context={c} T={:.2} RH={:.2} CO2={:.0} action={} reward={r:.3} decision={us}us",s.temp,s.rh,s.co2,NAMES[a]);
        writeln!(log,"{step},{c},{:.3},{:.3},{:.3},{:.3},{:.3},{},{:.3},{:.3},{:.3},{r:.6},{us}",s.temp,s.rh,s.co2,s.voc,s.hr,NAMES[a],next.temp,next.rh,next.co2)?;
        log.flush()?;
        save(&mem)?;
        s=next;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn state()->State{State{temp:28.0,rh:65.0,co2:1100.0,voc:120.0,hr:68.0}}
    #[test] fn valid_state(){assert!(state().valid());}
    #[test] fn ventilation_reduces_co2(){let s=state();assert!(simulate(s,1).co2<s.co2);}
    #[test] fn reward_bounded(){for a in 0..4{let s=state();assert!((0.0..=1.0).contains(&reward(s,simulate(s,a),a)));}}
    #[test] fn explores_unvisited(){let mut arms=[Arm::default();4];arms[0]=Arm{n:10,sum:9.0};assert_ne!(choose(&arms,[1.0,0.0,0.0,0.0]),0);}
    #[test] fn contexts_bounded(){assert!(context(state())<8);}
}
