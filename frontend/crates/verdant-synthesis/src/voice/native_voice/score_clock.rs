//! Experimental direct score-clock decoder for the admitted 0.1.0 voice.
//! The 200 Hz learned controllers keep their original clock. Their spectral
//! coefficients are sampled on a uniform physical 200 Hz lattice, while
//! oscillator and activity masks are provided on the physical sample grids.
//! This is an explicit offline API, not the worker's default output contract.
use std::collections::BTreeMap;
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sha2::{Digest,Sha256};
use crate::{Arrays, graph::{GraphSession, GraphTensor, TensorData},
    model::VoicePackage, parameters};
use super::super::{CONTROLS,validate_conditions,white_noise};

const SOURCE: &str = "8b6b7c584d1d2b0cd8550e38e3d303c24614e9a60f3689aea9320ad671f38412";
pub fn supports(package:&VoicePackage)->bool{
    hex::encode(Sha256::digest(&package.decoder_graph))==SOURCE
}
const EDGES: [(&str,&str);7] = [
    ("/low_decoder/Gather_4_output_0","score_f0_16"),
    ("/fullband/synthesizer/Gather_2_output_0","score_f0_48"),
    ("/low_decoder/Flatten_output_0","score_periodic_16"),
    ("/fullband/synthesizer/Flatten_output_0","score_periodic_48"),
    ("/low_decoder/Cast_11_output_0","score_active_16"),
    ("/fullband/synthesizer/Cast_15_output_0","score_active_48"),
    ("/fullband/Cast_output_0","score_highband_48"),
];
const CORE:usize=64;
const CONTEXT:usize=16;
const RATE:usize=48000;
const HOP:usize=240;
const MAX_FRAMES:usize=24000;

/// The source graph is immutable and independently admitted. This small
/// protobuf reader only derives a new interface from that exact graph.
#[derive(Clone,Copy)]
struct Field<'a>{number:u64,wire:u64,body:&'a[u8],raw:&'a[u8]}
fn vi(bytes:&[u8],offset:&mut usize)->Result<u64>{
    let mut result=0;
    for shift in (0..64).step_by(7){
        let value=*bytes.get(*offset).context("truncated protobuf varint")?;
        *offset+=1;
        ensure!(shift<63||value<=1,"protobuf varint overflow");
        result|=u64::from(value&127)<<shift;
        if value&128==0{return Ok(result)}
    }
    anyhow::bail!("protobuf varint overflow")
}
fn fields(bytes:&[u8])->Result<Vec<Field<'_>>>{
    let mut offset=0;
    let mut out=Vec::new();
    while offset<bytes.len(){
        let start=offset;
        let tag=vi(bytes,&mut offset)?;
        let (number,wire)=(tag>>3,tag&7);
        ensure!(number!=0,"invalid protobuf field");
        let size=match wire{
            0=>{let b=offset;vi(bytes,&mut offset)?;out.push(Field{number,wire,body:&bytes[b..offset],raw:&bytes[start..offset]});continue},
            1=>8,5=>4,
            2=>usize::try_from(vi(bytes,&mut offset)?)?,
            _=>anyhow::bail!("unsupported protobuf wire type"),
        };
        let end=offset.checked_add(size).filter(|&n|n<=bytes.len()).context("truncated protobuf field")?;
        out.push(Field{number,wire,body:&bytes[offset..end],raw:&bytes[start..end]});
        offset=end;
    }
    Ok(out)
}
fn put_varint(out:&mut Vec<u8>,mut value:u64){
    while value>=128{out.push((value as u8&127)|128);value>>=7;}
    out.push(value as u8)
}
fn blob(out:&mut Vec<u8>,number:u64,value:&[u8]){
    put_varint(out,number*8+2);put_varint(out,value.len() as u64);out.extend_from_slice(value);
}
fn message(number:u64,value:&[u8])->Vec<u8>{
    let mut out=Vec::new();blob(&mut out,number,value);out
}
fn input_info(name:&str)->Vec<u8>{
    // ValueInfoProto(TypeProto.Tensor(FLOAT, [1, symbolic sample count])).
    let mut shape=message(1,&[8,1]);
    let dim=message(2,format!("score_samples_{}",name.rsplit('_').next().unwrap()).as_bytes());
    blob(&mut shape,1,&dim);
    let mut tensor=vec![8,1];blob(&mut tensor,2,&shape);
    let mut info=message(1,name.as_bytes());blob(&mut info,2,&message(1,&tensor));info
}
fn derive_graph(original:&[u8])->Result<Vec<u8>>{
    ensure!(hex::encode(Sha256::digest(original))==SOURCE,
        "score-clock decoder requires the exact admitted 0.1.0 decoder; a new graph needs an explicit port");
    let mut replaced=[false;7];
    let mut model=Vec::with_capacity(original.len()+1024);
    let mut graphs=0;
    for field in fields(original)?{
        if field.number!=7{model.extend_from_slice(field.raw);continue}
        ensure!(field.wire==2,"invalid ModelProto graph");
        graphs+=1;
        let mut graph=Vec::with_capacity(field.body.len());
        for item in fields(field.body)?{
            if item.number==1 && item.wire==2{
                let node=fields(item.body)?;
                let outputs:Vec<_>=node.iter().filter(|f|f.number==2&&f.wire==2).collect();
                if outputs.len()==1{
                    if let Some(index)=EDGES.iter().position(|&(old,_)|old.as_bytes()==outputs[0].body){
                        ensure!(!replaced[index],"duplicate pinned graph edge");
                        replaced[index]=true;
                        let (old,new)=EDGES[index];
                        let mut identity=message(1,new.as_bytes());
                        blob(&mut identity,2,old.as_bytes());
                        blob(&mut identity,3,format!("score_clock/{new}").as_bytes());
                        blob(&mut identity,4,b"Identity");
                        blob(&mut graph,1,&identity);
                        continue
                    }
                }
            }
            graph.extend_from_slice(item.raw);
        }
        for (_,name) in EDGES{blob(&mut graph,11,&input_info(name));}
        blob(&mut model,7,&graph);
    }
    ensure!(graphs==1&&replaced.iter().all(|&v|v),"incomplete pinned score-clock graph derivation");
    Ok(model)
}

#[derive(Clone,Copy,Debug)]
struct Position{r:f64,score_time:f64,index:usize,lo:usize,hi:usize}
#[derive(Debug)]
struct Clock{source:Vec<usize>,score:Vec<f64>,origin:f64,frames:usize,count:usize}
impl Clock{
    fn new(render:&[f64],score:&[f64],source_frames:usize,origin:f64)->Result<Self>{
        ensure!(render.len()==score.len()&&(2..=8193).contains(&score.len())
            &&(1..=MAX_FRAMES).contains(&source_frames)&&origin.is_finite()&&origin.abs()<1e8
            &&render[0]==0.&&score[0]==0.
            &&render.iter().chain(score).all(|v|v.is_finite())
            &&render.windows(2).all(|w|w[0]<=w[1])
            &&score.windows(2).all(|w|w[0]<w[1])
            &&*score.last().unwrap()<=120.,"invalid physical score clock");
        let source:Vec<_>=render.iter().map(|&t|(t*200.).round() as usize).collect();
        ensure!(source.last()==Some(&source_frames)&&source.iter().zip(render)
            .all(|(&n,&t)|(n as f64/200.-t).abs()<1e-8),"source boundaries must be on the acoustic lattice");
        let mut clock=Self{source,score:score.to_vec(),origin,frames:0,count:0};
        clock.count=*clock.boundaries(RATE).last().unwrap();
        clock.frames=clock.count.div_ceil(HOP);
        ensure!((1..=MAX_FRAMES).contains(&clock.frames),"empty or oversized physical decoder clock");
        Ok(clock)
    }
    fn boundaries(&self,rate:usize)->Vec<usize>{
        let zero=(self.origin*rate as f64).round() as i64;
        self.score.iter().map(|&t|(((self.origin+t)*rate as f64).round() as i64-zero) as usize).collect()
    }
    fn at(&self,b:&[usize],sample:usize)->Option<Position>{
        if sample>=*b.last()?{return None}
        let j=b.partition_point(|&x|x<=sample)-1;
        let (lo,hi)=(self.source[j],self.source[j+1]);
        if lo==hi{return None}
        let r=lo as f64+(hi-lo) as f64*(sample-b[j]) as f64/(b[j+1]-b[j]) as f64;
        // Sample-center evaluation in the authored interval, with only integer
        // boundary quantization (not the native 5 ms quantization).
        let score_time=self.score[j]+(self.score[j+1]-self.score[j])*
            ((sample-b[j]) as f64+0.5)/(b[j+1]-b[j]) as f64;
        Some(Position{r,score_time,index:(r.floor() as usize).clamp(lo,hi-1),lo,hi})
    }
}
struct Acoustic<'a>{a:&'a Arrays,semantic:&'a[f32],authored:Option<&'a parameters::AuthoredControl>}
impl Acoustic<'_>{
    fn active(&self,p:Position)->bool{self.a["active"].values[p.index]==1.}
    // The existing controller was conditioned on this native frame mask.
    // Do not turn a frame rejected by it into a newly voiced acoustic frame.
    // Direct authored UV can further gate this mask at the sample boundary.
    fn voiced(&self,p:Position)->bool{
        self.a["voiced"].values[p.index]==1.&&self.active(p)
            &&self.authored.is_none_or(|track|track.sample(p.score_time)>0.)
    }
    fn hz(&self,p:Position)->f32{
        self.authored.map_or_else(||self.a["f0_hz"].values[p.index] as f32,
            |track|track.sample(p.score_time) as f32)
    }
    fn bracket(&self,p:Position)->(usize,usize,f32){
        let x=p.r-0.5;
        let l=x.floor() as isize;
        let choose=|i:isize|{
            if i<p.lo as isize||i>=p.hi as isize{return p.index}
            let i=i as usize;
            if self.a["voiced"].values[i]!=self.a["voiced"].values[p.index]
                ||self.a["active"].values[i]!=self.a["active"].values[p.index]{p.index}else{i}
        };
        (choose(l),choose(l+1),(x-x.floor()) as f32)
    }
    fn interpolated_hz(&self,p:Position)->f32{
        // The authored wire track already defines interpolation in score time.
        // Do not reinterpolate its earlier acoustic-center samples.
        if self.authored.is_some(){return self.hz(p);}
        let (l,r,w)=self.bracket(p);
        let v=&self.a["f0_hz"].values;
        v[l] as f32*(1.-w)+v[r] as f32*w
    }
}
struct SampleGrid{f0:Vec<f32>,gate:Vec<f32>,active:Vec<f32>,high:Vec<f32>,prefix:Vec<f64>}
/// Neumaier compensated accumulation. A plain f64 sum of a constant fraction
/// drifts by a per-step rounding bias once the total reaches the next binade,
/// and over a long constant-frequency segment that bias exceeds the phase
/// gate without any real divergence between the two oscillator clocks.
struct PhaseSum{total:f64,correction:f64}
impl PhaseSum{
    fn new()->Self{Self{total:0.,correction:0.}}
    fn add(&mut self,value:f64){
        let next=self.total+value;
        self.correction+=if self.total.abs()>=value.abs(){(self.total-next)+value}else{(value-next)+self.total};
        self.total=next;
    }
    fn value(&self)->f64{self.total+self.correction}
}
fn samples(clock:&Clock,a:&Acoustic<'_>,rate:usize)->SampleGrid{
    let b=clock.boundaries(rate);
    let hop=rate/200;
    let len=clock.frames*hop;
    let mut grid=SampleGrid{f0:Vec::with_capacity(len),gate:Vec::with_capacity(len),
        active:Vec::with_capacity(len),high:Vec::with_capacity(len),prefix:vec![0.]};
    let mut phase=PhaseSum::new();
    for n in 0..len{
        let p=clock.at(&b,n);
        let active=p.is_some_and(|p|a.active(p));
        let voiced=p.is_some_and(|p|a.voiced(p));
        let hz=if voiced{a.interpolated_hz(p.unwrap())}else{300.};
        grid.f0.push(hz);
        grid.gate.push(if voiced{1.}else{0.});
        grid.active.push(if active{1.}else{0.});
        grid.high.push(if active&&a.semantic[p.unwrap().index*16+6]<=0.5{1.}else{0.});
        phase.add(f64::from(hz)/rate as f64);
        if (n+1)%hop==0{grid.prefix.push(phase.value());}
    }
    // Native voiced transitions retain a short physical-time cosine gate.
    // Do not divide by duration or compensate amplitude.
    let fade=rate/400;
    let mut start=0;
    while start<len{
        if grid.gate[start]==0.{start+=1;continue}
        let mut end=start+1;
        while end<len&&grid.gate[end]!=0.{end+=1;}
        let m=fade.min(end-start);
        for i in 0..m{
            let v=(std::f64::consts::FRAC_PI_2*i as f64/(fade-1) as f64).sin().powi(2) as f32;
            grid.gate[start+i]*=v;
            grid.gate[end-1-i]*=v;
        }
        start=end;
    }
    grid
}
/// One physical phase integral, sampled on both oscillator clocks. A low
/// increment is the sum of the three corresponding high-rate increments.
/// Carry the float32 rounding residual so it cannot accumulate across cores.
/// Both accumulators are compensated so a long constant-frequency segment
/// cannot turn per-step rounding bias into a false divergence.
/// This does not change the high-rate F0 or apply a time-map derivative.
fn share_phase_clock(low:&mut SampleGrid,high:&SampleGrid)->Result<()>{
    ensure!(low.f0.len()*3==high.f0.len()&&low.prefix.len()==high.prefix.len(),
        "physical oscillator grids disagree");
    low.prefix.clear();low.prefix.push(0.);
    let mut phase=PhaseSum::new();let mut residual=0.;
    for (n,(hz,three)) in low.f0.iter_mut().zip(high.f0.chunks_exact(3)).enumerate(){
        let exact=three.iter().map(|&v|f64::from(v)).sum::<f64>()/3.+residual;
        *hz=exact as f32;
        residual=exact-f64::from(*hz);
        phase.add(f64::from(*hz)/16000.);
        if (n+1)%80==0{
            let expected=high.prefix[low.prefix.len()];
            let value=phase.value();
            ensure!((value-expected).abs()<1e-6,"low/high physical phase divergence");
            low.prefix.push(value);
        }
    }
    Ok(())
}
fn phase_error(a:f64,b:f64)->f64{((a-b+0.5).rem_euclid(1.)-0.5).abs()}

fn frame_controls(clock:&Clock,a:&Acoustic<'_>,controls:&BTreeMap<String,Vec<f32>>)
    ->(BTreeMap<String,Vec<f32>>,Vec<u8>,Vec<u8>){
    let b=clock.boundaries(RATE);
    let mut values:BTreeMap<String,Vec<f32>>=CONTROLS.into_iter().chain([("semantic",16),("f0_hz",1)])
        .map(|(key,width)|(key.into(),Vec::with_capacity(clock.frames*width))).collect();
    let mut voiced=Vec::with_capacity(clock.frames);
    let mut active=Vec::with_capacity(clock.frames);
    for frame in 0..clock.frames{
        let center=frame*HOP+HOP/2;
        let p=clock.at(&b,center).filter(|&p|a.active(p)).or_else(||
            (frame*HOP..(frame+1)*HOP).filter_map(|n|clock.at(&b,n)
                .filter(|&p|a.active(p)).map(|p|(n.abs_diff(center),p)))
                .min_by_key(|&(distance,_)|distance).map(|(_,p)|p));
        active.push(u8::from(p.is_some()));
        voiced.push(u8::from(p.is_some_and(|p|a.voiced(p))));
        for (key,width) in CONTROLS{
            let row=values.get_mut(key).unwrap();
            if let Some(p)=p{
                let (l,r,w)=a.bracket(p);
                let src=&controls[key];
                row.extend((0..width).map(|i|src[l*width+i]*(1.-w)+src[r*width+i]*w));
            }else{row.resize(row.len()+width,if key=="harmonic_logits"{0.}else{-12.});}
        }
        let row=values.get_mut("semantic").unwrap();
        if let Some(p)=p{row.extend_from_slice(&a.semantic[p.index*16..(p.index+1)*16]);}
        else{row.resize(row.len()+16,0.);}
        values.get_mut("f0_hz").unwrap().push(p.filter(|&p|a.voiced(p)).map_or(0.,|p|a.hz(p)));
    }
    (values,voiced,active)
}
fn decode(package:&VoicePackage,clock:&Clock,a:&Acoustic<'_>,controls:&BTreeMap<String,Vec<f32>>,
    options:&Value,seed:u64)->Result<super::decode::Decoded>{
    let model=derive_graph(&package.decoder_graph)?;
    let mut session=GraphSession::new(&model,options,2)?;
    let (inputs,outputs)=super::decode::decoder_abi();
    let mut abi=inputs.to_vec();
    for (_,name) in EDGES{abi.push((name,1,&[1,-1]));}
    session.require_interface(&abi,outputs)?;
    let (frames,voiced,active)=frame_controls(clock,a,controls);
    let high=samples(clock,a,48000);
    let mut low=samples(clock,a,16000);
    share_phase_clock(&mut low,&high)?;
    let mut waves:BTreeMap<String,Vec<f32>>=["waveform","lowband","periodic_high","noise_high","waveform16"]
        .into_iter().map(|name|(name.into(),Vec::with_capacity(clock.count))).collect();
    for first in (0..clock.frames).step_by(CORE){
        let last=(first+CORE).min(clock.frames);
        let begin=first.saturating_sub(CONTEXT);
        let end=(last+CONTEXT).min(clock.frames);
        let count=end-begin;
        let mut input=BTreeMap::new();
        for (key,width) in CONTROLS.into_iter().chain([("semantic",16),("f0_hz",1)]){
            let shape=if key=="f0_hz"{vec![1,count as i64]}else{vec![1,count as i64,width as i64]};
            input.insert(key.into(),GraphTensor::f32(shape,frames[key][begin*width..end*width].to_vec())?);
        }
        for (key,v) in [("voiced",&voiced),("active",&active)]{
            input.insert(key.into(),GraphTensor::new(vec![1,count as i64],TensorData::Bool(v[begin..end].to_vec()))?);
        }
        for (suffix,grid,hop,noise_seed) in [("16",&low,80,seed),("48",&high,240,seed^0x48000)]{
            let (start,stop)=(begin*hop,end*hop);
            for (key,v) in [("f0",&grid.f0),("periodic",&grid.gate),("active",&grid.active)]{
                input.insert(format!("score_{key}_{suffix}"),GraphTensor::f32(vec![1,(stop-start) as i64],v[start..stop].to_vec())?);
            }
            if hop==240{input.insert("score_highband_48".into(),GraphTensor::f32(vec![1,(stop-start) as i64],grid.high[start..stop].to_vec())?);}
            input.insert(format!("white_noise{suffix}"),GraphTensor::f32(vec![1,(stop-start) as i64],white_noise(noise_seed,stop-start,start))?);
            input.insert(format!("phase{suffix}_in"),GraphTensor::new(vec![1],TensorData::F64(vec![grid.prefix[begin].rem_euclid(1.)]))?);
        }
        let output=session.run(input)?;
        for (suffix,grid) in [("16",&low),("48",&high)]{
            let value=&output[&format!("phase{suffix}_out")];
            let actual=value.f64_values()?[0];
            ensure!(value.shape==[1]&&(0. ..1.).contains(&actual)&&phase_error(actual,grid.prefix[end].rem_euclid(1.))<=1e-7,
                "physical phase clock mismatch");
        }
        for (name,hop) in [("waveform",240),("lowband",240),("periodic_high",240),("noise_high",240),("waveform16",80)]{
            let wave=&output[name];
            ensure!(wave.shape==[1,(count*hop) as i64],"physical waveform length mismatch");
            waves.get_mut(name).unwrap().extend_from_slice(&wave.f32_values()?[(first-begin)*hop..(last-begin)*hop]);
        }
    }
    let count16=*clock.boundaries(16000).last().unwrap();
    for (name,values) in &mut waves{values.truncate(if name=="waveform16"{count16}else{clock.count});}
    let pcm=&waves["waveform"];
    ensure!(pcm.len()==clock.count&&pcm.iter().zip(&high.active).all(|(&s,&active)|s.is_finite()&&(active!=0.||s==0.)),
        "physical waveform failed length, finite or exact rest contract");
    Ok(super::decode::Decoded{waves,phase16:low.prefix.last().unwrap().rem_euclid(1.),
        phase48:high.prefix.last().unwrap().rem_euclid(1.)})
}

/// Independent physical PCM placement negotiated with the caller.
pub struct PhysicalRender<'a>{
    pub render:&'a [f64],
    pub score:&'a [f64],
    pub origin_seconds:f64,
    pub authored_control:Option<&'a Value>,
}
impl PhysicalRender<'_>{
    pub fn boundaries(&self,rate:u32)->Vec<usize>{
        let zero=(self.origin_seconds*rate as f64).round();
        self.score.iter().map(|&t|(((self.origin_seconds+t)*rate as f64).round()-zero) as usize).collect()
    }
    /// Only genuine gaps have no acoustic phone. Do not confuse UV with rest.
    pub fn rests(&self,active:&[f64])->Vec<[f64;2]>{
        self.render.windows(2).zip(self.score.windows(2)).filter_map(|(r,s)|{
            let first=(r[0]*200.).round()as usize;
            let last=(r[1]*200.).round()as usize;
            (s[1]>s[0] && (first==last || active.get(first..last).is_some_and(|v|v.iter().all(|&x|x==0.))))
                .then_some([s[0],s[1]])
        }).collect()
    }
}
pub(super) fn decode_conditions(package:&VoicePackage,target:&Arrays,semantic:&[f32],
    controls:&BTreeMap<String,Vec<f32>>, options:&Value,seed:u64,physical:&PhysicalRender<'_>)
    ->Result<super::decode::Decoded>{
    let n=validate_conditions(target)?;
    ensure!(semantic.len()==n*16&&semantic.iter().all(|v|v.is_finite()),"invalid semantic frame clock");
    let clock=Clock::new(physical.render,physical.score,n,physical.origin_seconds)?;
    let authored=physical.authored_control.filter(|v|!v.is_null()).map(|track|
        parameters::AuthoredControl::new(track,parameters::CONTINUITY_MAX_CONTROL_POINTS,
            parameters::CONTINUITY_MAX_SECONDS,parameters::NATIVE_F0_RANGE)).transpose()?;
    decode(package,&clock,&Acoustic{a:target,semantic,authored:authored.as_ref()},controls,options,seed)
}

/// Output DSP still needs the original phone owners, but at physical
/// boundaries. Build a compact variable-duration control timeline; collapsed
/// gaps get explicit silence cells and authored UV is a separate gate.
pub fn output_controls(source:&crate::AcousticControlTrack,physical:&PhysicalRender<'_>,rate:u32)
    ->Result<(crate::AcousticControlTrack,Vec<f64>)>{
    ensure!(rate>0,"invalid physical output rate");
    let clock=Clock::new(physical.render,physical.score,source.f0_hz.len(),physical.origin_seconds)?;
    let bounds=clock.boundaries(rate as usize);
    let authored=physical.authored_control.filter(|v|!v.is_null()).map(|track|
        parameters::AuthoredControl::new(track,parameters::CONTINUITY_MAX_CONTROL_POINTS,
            parameters::CONTINUITY_MAX_SECONDS,parameters::NATIVE_F0_RANGE)).transpose()?;
    let mut out=crate::AcousticControlTrack{f0_hz:vec![],voiced:vec![],phonetic_classes:vec![],
        phone_identity:vec![],segment_identity:vec![],continuity_identity:vec![],
        period_seconds:source.period_seconds,origin_seconds:0.};
    let mut edges=Vec::new();
    let mut prior=None;
    for i in 0..*bounds.last().unwrap(){
        let p=clock.at(&bounds,i).filter(|p|source.continuity_identity[p.index]>=0);
        let f0=p.map_or(0.,|p|if source.voiced[p.index]{
            authored.as_ref().map_or(source.f0_hz[p.index],|track|track.sample(p.score_time))
        }else{0.});
        let key=(p.map(|p|p.index),f0>0.);
        if prior==Some(key){continue;}
        prior=Some(key);
        edges.push(i as f64/rate as f64);
        out.f0_hz.push(f0);out.voiced.push(f0>0.);
        out.phonetic_classes.push(p.map_or_else(||"silence".into(),|p|source.phonetic_classes[p.index].clone()));
        out.phone_identity.push(p.map_or(0,|p|source.phone_identity[p.index]));
        out.segment_identity.push(p.map_or(-1,|p|source.segment_identity[p.index]));
        out.continuity_identity.push(p.map_or(-1,|p|source.continuity_identity[p.index]));
    }
    edges.push(*bounds.last().unwrap()as f64/rate as f64);
    Ok((out,edges))
}

/// A distinct PCM contract: these samples are ALREADY on the authored score
/// clock. Passing this to legacy retime_phrase_pcm would be a caller error.
#[derive(Debug)]
pub struct PhysicalPhrase{
    pub samples:Vec<f32>,
    pub sample_rate:u32,
    pub score_origin_seconds:f64,
    pub acoustic_frames:usize,
    pub physical_filter_frames:usize,
}
/// Render the admitted voice directly on the physical 48kHz score clock.
/// No F0 derivative compensation, no post-decode per-phone resampling.
/// The normal worker remains unchanged until its distinct PCM/cache/trace
/// contract and output-rate conversion have been integrated and tested.
pub fn render_score(package:&VoicePackage,score:&Value,provided_control:Option<&Value>,
    options:&Value,origin_seconds:f64,seed:u64)->Result<PhysicalPhrase>{
    let plan=parameters::plan_voice_score(&package.voice,score,provided_control,options)?;
    let reference=parameters::plan_native_reference_score(&package.voice,score,provided_control,options)?;
    ensure!(reference.duration_frames==plan.duration_frames
        && reference.metadata["time_map_render_seconds"]==plan.metadata["time_map_render_seconds"]
        && reference.metadata["time_map_authored_seconds"]==plan.metadata["time_map_authored_seconds"],
        "reference changed the original acoustic time map");
    let target=super::super::conditions_for_package(&plan,package)?;
    let reference_conditions=super::super::controller_conditions_for_package(&reference,package)?;
    let reference_f0=super::super::native_reference_from_plan(&reference)?;
    let semantic=super::features(&target,&plan)?;
    let (controller,_)=super::super::controller_conditions(&target,&reference_f0,Some(&reference_conditions))?;
    let n=validate_conditions(&target)?;
    ensure!(semantic.len()==n*16&&semantic.iter().all(|v|v.is_finite()),"invalid semantic frame clock");
    let render:Vec<f64>=serde_json::from_value(plan.metadata["time_map_render_seconds"].clone())?;
    let score:Vec<f64>=serde_json::from_value(plan.metadata["time_map_authored_seconds"].clone())?;
    let clock=Clock::new(&render,&score,n,origin_seconds)?;
    let mut recurrent=GraphSession::new(&package.context_graph,options,2)?;
    super::controls::require_recurrent_abi(&recurrent)?;
    let mut accepted=GraphSession::new(&package.local_graph,options,2)?;
    super::controls::require_accepted_abi(&accepted)?;
    let controls=super::controls::predict(&controller,n,&mut recurrent,&mut accepted,&package.phone_table)?;
    let authored=provided_control.filter(|v|!v.is_null()).map(|track|
        parameters::AuthoredControl::new(track,parameters::CONTINUITY_MAX_CONTROL_POINTS,
            parameters::CONTINUITY_MAX_SECONDS,parameters::NATIVE_F0_RANGE)).transpose()?;
    let a=Acoustic{a:&target,semantic:&semantic,authored:authored.as_ref()};
    let mut decoded=decode(package,&clock,&a,&controls,options,seed)?;
    let samples=decoded.waves.remove("waveform").unwrap();
    Ok(PhysicalPhrase{samples,sample_rate:48000,score_origin_seconds:origin_seconds,
        acoustic_frames:n,physical_filter_frames:clock.frames})
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn physical_clock_retains_collapsed_gap_and_negative_origin(){
        let c=Clock::new(&[0.,0.08,0.08,0.125],&[0.,0.081081,0.082081,0.125216],25,-0.037619).unwrap();
        for rate in [16000,48000]{
            let b=c.boundaries(rate);
            assert_eq!(b[2]-b[1],rate/1000);
            assert!(c.at(&b,b[1]-1).is_some());
            assert!(c.at(&b,b[1]).is_none());
            assert!(c.at(&b,b[2]-1).is_none());
            assert_eq!(c.at(&b,b[2]).unwrap().index,16);
            assert!(c.at(&b,*b.last().unwrap()).is_none());
        }
    }
    #[test]
    fn unadmitted_graph_and_invalid_clock_fail_closed(){
        assert!(derive_graph(b"not the admitted graph").is_err());
        assert!(Clock::new(&[0.,0.005],&[0.,0.],1,0.).is_err());
        assert!(Clock::new(&[0.,0.006],&[0.,0.006],1,0.).is_err());
    }
    #[test]
    fn authored_subframe_control_and_shared_phase_clock(){
        use serde_json::json;
        use crate::NumericArray;
        let c=Clock::new(&[0.,0.085],&[0.,0.081081],17,-0.037619).unwrap();
        let mut arrays=Arrays::new();
        for (key,kind,value) in [("active","bool",1.),("voiced","bool",1.),("f0_hz","float32",220.)]{
            arrays.insert(key.into(),NumericArray::new(vec![17],kind,vec![value;17]).unwrap());
        }
        let semantic=vec![0.;17*16];
        let track=parameters::AuthoredControl::new(&json!({
            "frame_times_seconds":[0.,0.030,0.031,0.033,0.034,0.060,0.061,0.081081],
            "f0_hz":[220.,220.,246.,246.,220.,0.,220.,0.],
            "uv":[false,false,false,false,false,true,false,true]
        }),32,1.,parameters::NATIVE_F0_RANGE).unwrap();
        let a=Acoustic{a:&arrays,semantic:&semantic,authored:Some(&track)};
        let high=samples(&c,&a,48000);
        let mut low=samples(&c,&a,16000);
        assert!((high.f0[1536]-246.).abs()<1e-5,"subframe PIT plateau must survive");
        assert_eq!(high.f0[2904],300.,"authored UV does not borrow a pitched cycle");
        assert_eq!(high.gate[2904],0.);
        assert_eq!(high.active[2904],1.,"UV is not a rest");
        share_phase_clock(&mut low,&high).unwrap();
        for (&lo,&hi) in low.prefix.iter().zip(&high.prefix){assert!((lo-hi).abs()<1e-7);}
    }
    #[test]
    fn long_phase_clock_does_not_accumulate_f32_rounding(){
        // Adversarial non-grid ratios, long enough to expose accumulated phase.
        let f0:Vec<f32>=(0..240*2000).map(|i| 200.+1800.*((i%137)as f32/137.)).collect();
        let mut prefix=vec![0.];let mut phase=0.;
        for (i,&hz) in f0.iter().enumerate(){
            phase+=f64::from(hz)/48000.;
            if (i+1)%240==0{prefix.push(phase);}
        }
        let n=f0.len()/3;
        let high=SampleGrid{f0,gate:vec![],active:vec![],high:vec![],prefix};
        let mut low=SampleGrid{f0:vec![300.;n],gate:vec![],active:vec![],high:vec![],prefix:vec![0.;high.prefix.len()]};
        share_phase_clock(&mut low,&high).unwrap();
        for (&lo,&hi) in low.prefix.iter().zip(&high.prefix){assert!((lo-hi).abs()<1e-7);}
    }
    #[test]
    fn fully_voiced_constant_frequency_does_not_trip_the_phase_gate(){
        // A constant 2000 Hz segment steps the low-rate grid by exactly 1/8 and
        // the high-rate grid by a fraction that is not exactly 1/24. Once the
        // physical phase enters the [2^16, 2^17) binade, a plain f64 high-side
        // sum picks up a per-step rounding bias wide enough to exceed the whole
        // 1e-6 gate tolerance, so the two grids may agree only under
        // compensated accumulation. 46 s keeps the whole second half inside
        // that binade and stays under the decoder frame limit.
        let seconds=46;
        let frames=200*seconds;
        use crate::NumericArray;
        let c=Clock::new(&[0.,seconds as f64],&[0.,seconds as f64],frames,0.).unwrap();
        let mut arrays=Arrays::new();
        for (key,value) in [("active",1.),("voiced",1.),("f0_hz",2000.)]{
            arrays.insert(key.into(),NumericArray::new(vec![frames],if key=="active"||key=="voiced"{"bool"}else{"float32"},
                vec![value;frames]).unwrap());
        }
        let semantic=vec![0.;frames*16];
        let a=Acoustic{a:&arrays,semantic:&semantic,authored:None};
        let high=samples(&c,&a,48000);
        let mut low=samples(&c,&a,16000);
        assert!(high.f0.iter().all(|&v|(v-2000_f32).abs()<1e-3)
            &&low.f0.iter().all(|&v|(v-2000_f32).abs()<1e-3),
            "a fully voiced constant segment must produce one constant frequency on both grids");
        // Assert the regime first: recomputing the same physical integral as a
        // plain f64 sum must really exceed the gate. Without this the constant
        // segment would pass either way, and only a biased plain sum makes the
        // compensated agreement meaningful.
        let mut plain=vec![0.];let mut sum=0.;
        for (n,&v) in high.f0.iter().enumerate(){
            sum+=f64::from(v)/48000.;
            if (n+1)%240==0{plain.push(sum);}
        }
        let worst_plain=high.prefix.iter().zip(&plain).skip(1).map(|(&a,&b)|(a-b).abs()).fold(0.,f64::max);
        assert!(worst_plain>1e-6,"plain 2000 Hz phase bias must exceed the gate, else this test proves nothing");
        assert!(*high.prefix.last().unwrap()>65536.&&*high.prefix.last().unwrap()<131072.,
            "the segment must reach the binade the gate is sensitive to");
        share_phase_clock(&mut low,&high).unwrap();
        for (&lo,&hi) in low.prefix.iter().zip(&high.prefix){assert!((lo-hi).abs()<1e-7);}
    }

    #[test]
    #[ignore="requires canonical independently pinned voice and ORT library"]
    fn real_score_clock_decoder(){
        use serde_json::json;
        let path=std::path::PathBuf::from(std::env::var_os("VERDANT_SCORE_CLOCK_VOICE").unwrap());
        let pin=std::env::var("VERDANT_SCORE_CLOCK_MANIFEST_SHA256").unwrap();
        let voice=crate::model::load_voice_package_with_manifest_pin(&path,&pin).unwrap();
        let gap_score=json!({"title":"collapsed gap regression","synthesis":{"prosody_mode":"step","vowel_balance_db":0},
            "segments":[{"vowel":"a","duration_seconds":0.081081,"midi_note":69,"gap_after_seconds":0.001},
                {"vowel":"a","duration_seconds":0.043135,"midi_note":69,"gap_after_seconds":0.001},
                {"vowel":"a","duration_seconds":0.050919,"midi_note":69}]});
        let origin=-0.037619_f64;
        let result=render_score(&voice,&gap_score,None,&json!({}),origin,10008).unwrap();
        let sample=|t:f64|(((t+origin)*48000.).round()-(origin*48000.).round()) as usize;
        assert_eq!(result.samples.len(),sample(0.081081+0.001+0.043135+0.001+0.050919));
        for (start,end) in [(0.081081,0.082081),(0.125216,0.126216)]{
            assert_eq!(sample(end)-sample(start),48);
            assert!(result.samples[sample(start)..sample(end)].iter().all(|&s|s==0.));
        }
        // A real-graph authored curve, including an intra-hop pitch excursion
        // and a terminal sentinel. The oscillator must accept the actual
        // track rather than only the earlier controller's center samples.
        let curve_score=json!({"title":"direct authored control","synthesis":{"prosody_mode":"step","vowel_balance_db":0},
            "segments":[{"vowel":"a","duration_seconds":0.401081,"midi_note":69}]});
        let curve=json!({"frame_times_seconds":[0.,0.070,0.071,0.073,0.074,0.190,0.195,0.275,0.280,0.401081],
            "f0_hz":[440.,440.,493.,493.,440.,440.,523.25,523.25,440.,0.],
            "uv":[false,false,false,false,false,false,false,false,false,true]});
        let result=render_score(&voice,&curve_score,Some(&curve),&json!({}),0.,10008).unwrap();
        assert_eq!(result.samples.len(),(0.401081*48000_f64).round() as usize);
        assert!(result.samples.iter().all(|s|s.is_finite()));
        for (start,end,hz) in [(0.095_f64,0.175_f64,440.),(0.210,0.260,523.25)]{
            let x=&result.samples[(start*48000.).round() as usize..(end*48000.).round() as usize];
            let rms=(x.iter().map(|&v|f64::from(v).powi(2)).sum::<f64>()/x.len() as f64).sqrt();
            assert!(rms>0.005,"voiced plateau collapsed");
            let lag=48000./hz;
            let lo=(lag*0.8)as usize;let hi=(lag*1.2)as usize;
            let corr=|k:usize|{
                let (mut ab,mut aa,mut bb)=(0.,0.,0.);
                for (&a,&b) in x.iter().zip(&x[k..]){
                    let (a,b)=(f64::from(a),f64::from(b));ab+=a*b;aa+=a*a;bb+=b*b;
                }
                ab/(aa*bb).sqrt().max(1e-20)
            };
            let best=(lo..=hi).max_by(|&a,&b|corr(a).total_cmp(&corr(b))).unwrap();
            assert!(best>lo&&best<hi&&corr(best)>0.7,"plateau lacks periodicity");
            let (l,m,r)=(corr(best-1),corr(best),corr(best+1));
            let sub=best as f64+0.5*(l-r)/(l-2.*m+r);
            assert!((1200.*((48000./sub)/hz).log2()).abs()<5.,"actual PCM plateau is out of tune");
        }
        for midi in [57,69,78]{
            let durations=[0.162162,0.126486,0.081081,0.043135,0.050919];
            let seg:Vec<_>=durations.iter().map(|&d|json!({"vowel":"a","duration_seconds":d,"midi_note":midi})).collect();
            let score=json!({"title":"physical clock regression","synthesis":{"prosody_mode":"step","vowel_balance_db":0},"segments":seg});
            let r=render_score(&voice,&score,None,&json!({}),0.,10008).unwrap();
            let hz=440.*2f64.powf((midi as f64-69.)/12.);
            let expected=(durations.iter().sum::<f64>()*48000.).round() as usize;
            assert_eq!(r.samples.len(),expected);
            let mut t=0.;
            for d in durations{
                let first=(t*48000_f64).round() as usize;
                t+=d;
                let last=(t*48000_f64).round() as usize;
                let pad=480.min((last-first)/5);
                let x=&r.samples[first+pad..last-pad];
                let lag=48000./hz;
                let lo=(lag*0.8) as usize;
                let hi=((lag*1.2) as usize+2).min(x.len()/3);
                let mean=x.iter().map(|&v|f64::from(v)).sum::<f64>()/x.len() as f64;
                let x:Vec<_>=x.iter().map(|&v|f64::from(v)-mean).collect();
                let corr=|k:usize|{
                    let (mut ab,mut aa,mut bb)=(0.,0.,0.);
                    for (a,b) in x.iter().zip(&x[k..]){ab+=a*b;aa+=a*a;bb+=b*b;}
                    ab/(aa*bb).sqrt().max(1e-20)
                };
                let best=(lo..=hi).max_by(|&a,&b|corr(a).total_cmp(&corr(b))).unwrap();
                let (l,m,r)=(corr(best-1),corr(best),corr(best+1));
                assert!(m>0.7&&best>lo&&best<hi,"periodicity failed: {m}");
                let sub=best as f64+0.5*(l-r)/(l-2.*m+r);
                let cents=1200.*((48000./sub)/hz).log2();
                assert!(cents.abs()<5.,"{midi} {d} {cents} cents");
            }
        }
    }
}
