//! Read-only edge inference: no actuator transport.
use std::collections::VecDeque;
use std::io::{self, BufRead, Write};
use super::{State, Memory, NAMES, scores, context, simulate};

pub fn parse(line: &str) -> Option<State> {
    let v: Vec<f64> = line.split(',').map(|x| x.trim().parse()).collect::<Result<_,_>>().ok()?;
    if v.len()!=5 { return None; }
    let s=State{temp:v[0],rh:v[1],co2:v[2],voc:v[3],hr:v[4]};
    s.valid().then_some(s)
}
pub fn embedding(s: State) -> [f64;3] { s.signals() }
pub fn distance(a: [f64;3], b: [f64;3]) -> f64 {
    a.iter().zip(b).map(|(x,y)|(x-y).powi(2)).sum::<f64>().sqrt()
}
pub fn predict(window: &VecDeque<State>) -> Option<State> {
    let first=*window.front()?;
    let last=*window.back()?;
    let n=window.len().saturating_sub(1).max(1) as f64;
    Some(State{temp:last.temp+(last.temp-first.temp)/n,
        rh:(last.rh+(last.rh-first.rh)/n).clamp(0.0,100.0),
        co2:(last.co2+(last.co2-first.co2)/n).max(0.0),..last})
}
// Nearest verified observations only; no fabricated teacher answers.
pub fn recall(s: State, cases: &[(State,usize,f64)]) -> Option<usize> {
    cases.iter().filter(|(x,a,r)|x.valid() && *a<4 && r.is_finite() && *r>=0.75 && *r<=1.0)
        .map(|(x,a,_)|(distance(embedding(s),embedding(*x)),*a))
        .filter(|(d,_)|*d<=0.15)
        .min_by(|a,b|a.0.total_cmp(&b.0)).map(|(_,a)|a)
}
pub fn load_cases(path: &str) -> io::Result<Vec<(State,usize,f64)>> {
    let f=match std::fs::File::open(path){Ok(f)=>f,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(vec![]),Err(e)=>return Err(e)};
    let mut cases=Vec::new();
    for line in io::BufReader::new(f).lines().take(4096) {
        let line=line?;
        let p:Vec<_>=line.rsplitn(3,',').collect();
        if p.len()!=3 {continue;}
        if let (Some(s),Ok(a),Ok(r))=(parse(p[2]),p[1].parse::<usize>(),p[0].parse::<f64>()){
            if a<4 && r.is_finite() && (0.75..=1.0).contains(&r){cases.push((s,a,r));}
        }
    }
    Ok(cases)
}
pub fn recommend(s:State, mem:&Memory, cases:&[(State,usize,f64)]) -> Option<(usize,f64)> {
    if !s.valid(){return None;}
    // Shadow mode only: abstain outside illustrative operating envelope.
    if !(10.0..=40.0).contains(&s.temp) || s.co2>2500.0 {return None;}
    let arms=&mem[context(s)];
    let prior=scores(s);
    let recalled=recall(s,cases);
    let utility=|i:usize|{
        let a=arms[i];
        let learned=if a.n>=5 {a.sum/a.n as f64} else {0.5};
        let bonus=if recalled==Some(i){0.1}else{0.0};
        // World model is synthetic; do not infer safety from its score.
        let gain=(s.loss()-simulate(s,i).loss()).clamp(-1.0,1.0);
        0.45*prior[i]+0.35*learned+0.2*gain+bonus
    };
    let mut rank=[0,1,2,3];
    rank.sort_by(|&a,&b|utility(b).total_cmp(&utility(a)));
    let margin=utility(rank[0])-utility(rank[1]);
    (margin>=0.05).then_some((rank[0],margin))
}
pub fn shadow(mem:&Memory)->io::Result<()>{
    let cases=load_cases("verified_cases.csv")?;
    let mut window=VecDeque::with_capacity(50);
    let mut teacher=std::fs::OpenOptions::new().create(true).append(true).open("teacher_queue.csv")?;
    let mut count=0usize;
    for line in io::stdin().lock().lines(){
        let line=line?;
        let Some(s)=parse(&line) else {window.clear();count=0; eprintln!("ABSTAIN invalid input");continue;};
        if window.len()==50{window.pop_front();}
        window.push_back(s);
        count+=1;
        if count%50!=0 {continue;}
        let pred=predict(&window).unwrap_or(s);
        match recommend(s,mem,&cases){
            Some((a,m))=>println!("SHADOW action={} margin={:.3} predicted_temp={:.2} predicted_co2={:.0}",NAMES[a],m,pred.temp,pred.co2),
            None=>{
                println!("ABSTAIN review required");
                writeln!(teacher,"{},{},{},{},{}",s.temp,s.rh,s.co2,s.voc,s.hr)?;
                teacher.flush()?;
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn rejects_nan(){assert!(parse("NaN,55,700,120,68").is_none());}
    #[test] fn parses(){assert!(parse("26,55,700,120,68").is_some());}
    #[test] fn nearest_case(){let s=parse("26,55,700,120,68").unwrap();assert_eq!(recall(s,&[(s,0,0.9)]),Some(0));}
    #[test] fn refuses_bad_case(){let s=parse("26,55,700,120,68").unwrap();assert_eq!(recall(s,&[(s,9,0.9)]),None);}
    #[test] fn abstains_outside_envelope(){let s=parse("26,55,3000,120,68").unwrap();assert!(recommend(s,&Memory::default(),&[]).is_none());}
    #[test] fn prediction(){let mut w=VecDeque::new();w.push_back(parse("25,55,700,120,68").unwrap());w.push_back(parse("26,55,750,120,68").unwrap());assert_eq!(predict(&w).unwrap().temp,27.0);}
}
