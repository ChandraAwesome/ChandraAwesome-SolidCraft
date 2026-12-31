wit_bindgen::generate!({ path: "wit", world: "command-plugin" });
use craft::plugin::{commands, control, types::{FieldFailure, PluginError}};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value};
type Result<T> = std::result::Result<T, PluginError>;
struct Plugin;

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}
fn run(command: &str, params: Value) -> Result<Value> {
    if control::cancelled() { return Err(PluginError::Cancelled); }
    let reply=commands::run(command,&params.to_string())?;
    let value: Value=serde_json::from_str(&reply).map_err(|e|invalid(command,e))?;
    if value.get("error").is_some_and(|v|!v.is_null()) { return Err(invalid(command,value)); }
    Ok(value)
}
fn number(p: &Value, key: &str, default: f64) -> Result<f64> {
    let value=match p.get(key) { None=>default,Some(v)=>v.as_f64().ok_or_else(||invalid(key,"Expected a number"))? };
    if !value.is_finite() { return Err(invalid(key,"Expected a finite number")); }
    Ok(value)
}
fn boolean(p: &Value, key: &str, default: bool) -> Result<bool> {
    match p.get(key) { None=>Ok(default),Some(v)=>v.as_bool().ok_or_else(||invalid(key,"Expected true or false")) }
}
fn choice<'a>(p: &'a Value,key: &str,default: &'a str,choices: &[&str]) -> Result<&'a str> {
    let v=match p.get(key) { None=>default,Some(v)=>v.as_str().ok_or_else(||invalid(key,"Expected text"))? };
    if !choices.contains(&v) {return Err(invalid(key,"Unknown option"));} Ok(v)
}
fn prefix(p: &Value) -> Result<String> {
    let name=p.get("name").and_then(Value::as_str).unwrap_or("Spring");
    if name.is_empty() || name.len()>40 || !name.chars().all(|c|c.is_ascii_alphanumeric() || c=='_' || c=='-' || c==' ') {
        return Err(invalid("name","Use 1–40 letters, numbers, spaces, underscores or hyphens"));
    } Ok(name.to_string())
}
fn joint(name: &str,a: &str,b: &str,point: [f64;3],axis: [f64;3],kind: &str,limits: [f64;2]) -> Result<Value> {
    run("joint.create",json!({"name":name,"type":kind,"flip":true,"quiet":true,"limits":[limits],
        "a":{"occurrence":a,"point":point,"z":axis},"b":{"occurrence":b,"point":point,"z":axis}}))
}
fn angle(active_height: f64,halves: usize,diameter: f64,mean_half_pitch: f64) -> f64 {
    ((active_height/(halves as f64*diameter.hypot(mean_half_pitch))).asin()-mean_half_pitch.atan2(diameter)).to_degrees()
}
fn require_clear(report: &Value) -> Result<()> {
    if report["count"].as_u64()!=Some(0) || report["budget_exceeded"]==true || report["truncated"]==true
        || report["unchecked"].as_array().is_some_and(|v|!v.is_empty()) || report["pairs_not_checked"].as_u64().unwrap_or(0)>0 {
        return Err(invalid("travel",format!("Assembly clearance check failed or was incomplete. Adjust travel or dimensions. {report}")));
    } Ok(())
}
fn create(p: &Value) -> Result<Value> {
    let name=prefix(p)?;
    let mode=choice(p,"assembly","spring",&["spring","damper","coilover"])?;
    let spring=mode!="damper";
    let shock=if mode!="spring" {Some(Shock::parse(p,mode)?)} else {None};
    let d=number(p,"mean_diameter",50.0)?;
    let wire=number(p,"wire_diameter",4.0)?;
    let turns=number(p,"active_turns",6.0)?;
    let rest=if let Some(s)=&shock {s.rest} else {number(p,"rest_height",90.0)?};
    let low=if let Some(s)=&shock {s.low} else {number(p,"minimum_height",65.0)?};
    let high=if let Some(s)=&shock {s.high} else {number(p,"maximum_height",105.0)?};
    let profile=choice(p,"pitch_profile","uniform",&["uniform","variable"])?;
    let ends=choice(p,"ends","closed_ground",&["closed_ground","closed","open"])?;
    let hand=choice(p,"hand","right",&["right","left"])?;
    let finish=choice(p,"finish","red",&["red","black","steel"])?;
    let ratio=if profile=="variable" {number(p,"pitch_ratio",2.0)?} else {1.0};
    let ground=boolean(p,"ground_bottom",true)?;
    let study=boolean(p,"create_study",false)?;
    if !(1.0..=12.0).contains(&turns) || turns.fract()!=0.0 {return Err(invalid("active_turns","Use an integer from 1 to 12"));}
    if profile=="variable" && turns<2.0 {return Err(invalid("active_turns","Variable pitch needs at least 2 active turns"));}
    if !(0.5..=3.0).contains(&ratio) {return Err(invalid("pitch_ratio","Last-turn/first-turn pitch ratio must be 0.5–3"));}
    if !(2.0..=500.0).contains(&d) || !(0.2..=50.0).contains(&wire) || wire>d/5.0 {
        return Err(invalid("wire_diameter","Mean diameter must be 2–500 mm; wire 0.2–50 mm and at most one fifth of mean diameter"));
    }
    if low<=0.0 || low>rest || high<rest || high<=low || high>2000.0 {
        return Err(invalid("minimum_height","Require 0 < minimum <= neutral <= maximum <= 2000 mm, with nonzero travel"));
    }
    // Seat-to-active-wire offsets. A quarter-wire grind retains a robust terminal face.
    let end_offset=wire*match ends {"open"=>0.5,"closed"=>1.5,_=>0.75};
    let active=if spring {rest-2.0*end_offset} else {84.0};
    let active_low=if spring {low-2.0*end_offset} else {59.0};
    let active_high=if spring {high-2.0*end_offset} else {99.0};
    if active_low<=0.0 {return Err(invalid("minimum_height","Height must exceed the space occupied by the two ends"));}
    let n=turns as usize;
    let halves=2*n;
    let h=active/halves as f64;
    if active_high>=halves as f64*d.hypot(h) {return Err(invalid("maximum_height","Height exceeds linkage reach"));}
    let amin=angle(active_low,halves,d,h);
    let amax=angle(active_high,halves,d,h);
    if amin< -12.0 || amax>12.0 {return Err(invalid("travel","Keep half-coil tilt within +/-12 degrees; reduce travel or add turns"));}
    let weights: Vec<f64>=(0..n).map(|i| if n==1 {1.0} else {1.0+(ratio-1.0)*i as f64/(n-1) as f64}).collect();
    let sum: f64=weights.iter().sum();
    let pitches: Vec<f64>=weights.iter().map(|w|active*w/sum).collect();
    let q=amin.to_radians();
    let compressed_pitches: Vec<f64>=pitches.iter().map(|pitch|2.0*d*q.sin()+pitch*q.cos()).collect();
    if spring && compressed_pitches.iter().any(|pitch|*pitch<1.05*wire) {
        return Err(invalid("minimum_height","A tight turn would reach coil bind. Increase minimum height, reduce pitch ratio or use thinner wire"));
    }
    let state=run("joint.list",json!({}))?;
    if state["joints"].as_array().is_some_and(|js|js.iter().any(|j|j["name"].as_str().is_some_and(|s|s.starts_with(&format!("{name} / "))))) {
        return Err(invalid("name","A spring with this name already exists. Choose another name"));
    }
    let bottom=format!("{name} / Bottom");
    let top=format!("{name} / Top");
    let master=format!("{name} / Hinge 0");
    let stroke=format!("{name} / Stroke");
    let mut bodies=Vec::<String>::new();
    run("component.activate",json!({"component":"root"}))?;
    // References are owned by their end components, so they follow assembly motion.
    for (label,component,seat,is_top) in [("Bottom",&bottom,0.0,false),("Top",&top,rest,true)] {
        run("component.create",json!({"name":component,"parent":"root","activate":false,"grounded":!is_top}))?;
        // Built-in component origins/planes survive flexible insertion even when named
        // construction datums and joint-origin aliases are not carried by the host.
        let offset=shock.as_ref().map_or(0.0,|s|s.offset);
        let origin=seat+if is_top {offset} else {-offset};
        if origin!=0.0 {run("occurrence.move",json!({"occurrence":format!("{component}:1"),"translate":[0,0,origin],"move_grounded":true}))?;}
        if shock.is_some() {run("joint.origin",json!({"name":format!("{name} / {label} eye attachment"),"occurrence":component,"point":[0,0,origin],"z":[0,1,0]}))?;}
        run("component.activate",json!({"component":component}))?;
        run("construct.point.vertex",json!({"point":{"point":[0,0,seat]},"name":format!("{name} / {label} center")}))?;
        run("construct.plane.offset",json!({"base":"XY","offset":seat-origin,"name":format!("{name} / {label} seat plane")}))?;
        run("joint.origin",json!({"name":format!("{name} / {label} attachment"),"occurrence":component,"point":[0,0,seat],"z":[0,0,1]}))?;
        if spring && ends!="open" {
            let body=format!("{name} / {label} end coil");
            let start=if is_top {rest-end_offset} else {end_offset-wire};
            run("solid.coil",json!({"diameter":d,"section_size":wire,"section_position":"center","revolutions":1,
                "pitch":wire,"base":[0,0,start],"clockwise":hand=="left","operation":"new","body_name":body,"name":body}))?;
            if ends=="closed_ground" {
                run("solid.split_body",json!({"body":body,"trim_planes":[{"origin":[0,0,seat],"normal":[0,0,1]}],
                    "trim_piece":{"sides":[!is_top]},"name":format!("{name} / Ground {label} end")}))?;
            }
            bodies.push(body);
        }
        run("component.activate",json!({"component":"root"}))?;
    }
    if spring {
    let mut z=end_offset;
    for i in 0..halves {
        control::progress(i as f32/halves as f32,&format!("Building active half-coil {} of {}",i+1,halves));
        let body=format!("{name} / Half {}",i+1);
        let component=format!("{name} / Segment {}",i+1);
        let pitch=pitches[i/2];
        run("solid.coil",json!({"diameter":d,"section_size":wire,"section_position":"center","revolutions":0.5,
            "pitch":pitch,"base":[0,0,z],"start_angle":180*(i%2),"clockwise":hand=="left","operation":"new","body_name":body,"name":body}))?;
        run("component.create",json!({"name":component,"parent":"root","activate":false,"grounded":false}))?;
        run("component.move_bodies",json!({"bodies":[body],"component":component}))?;
        let previous=if i==0 {bottom.clone()} else {format!("{name} / Segment {i}")};
        let hinge=format!("{name} / Hinge {i}");
        let factor=if i==0 {1.0} else if i%2==0 {2.0} else {-2.0};
        joint(&hinge,&previous,&component,[if i%2==0 {d/2.0} else {-d/2.0},0.0,z],[0.0,1.0,0.0],"revolute",
            [(factor*amin).min(factor*amax),(factor*amin).max(factor*amax)])?;
        if i>0 {run("joint.motion_link",json!({"a":master,"b":hinge,"ratio":factor,"quiet":true}))?;}
        bodies.push(body);
        z+=pitch/2.0;
    }
    let end=format!("{name} / Top hinge");
    joint(&end,&format!("{name} / Segment {halves}"),&top,[d/2.0,0.0,z],[0.0,1.0,0.0],"revolute",[amin,amax])?;
    run("joint.motion_link",json!({"a":master,"b":end,"ratio":1,"quiet":true}))?;
    }
    joint(&stroke,&bottom,&top,[0.0,0.0,rest],[0.0,0.0,1.0],"slider",[low-rest,high-rest])?;
    let (color,metallic)=match finish {"black"=>("#242932",0.05),"steel"=>("#9CAEBB",0.8),_=>("#C92922",0.05)};
    if spring {run("appearance.assign",json!({"bodies":bodies,"color":color,"opacity":1,"pbr":{"metallic":metallic,"roughness":0.32,"dielectric_ior":1.5}}))?;}
    if let Some(s)=&shock {s.build(&name,&mut bodies,mode=="coilover",d,wire)?;}
    let mut checks=Vec::new();
    for height in [low,(low+rest)/2.0,rest,(rest+high)/2.0,high] {
        let drive=run("joint.drive",json!({"joint":stroke,"value":height-rest,"quiet":true}))?;
        let reached=drive["values"][0]["value"].as_f64().ok_or_else(||invalid("motion","No slider result"))?;
        if (reached-(height-rest)).abs()>0.001 || drive["conflicts"].as_array().is_some_and(|v|!v.is_empty()) || drive["errors"].as_array().is_some_and(|v|!v.is_empty()) {
            return Err(invalid("travel",format!("Could not reach height {height}: {drive}")));
        }
        let report=run("inspect.interference",json!({"bodies":bodies}))?;
        require_clear(&report)?;
        checks.push(json!({"seat_height_mm":height,"stroke_mm":reached,"interferences":0}));
    }
    run("joint.drive",json!({"joint":stroke,"value":0,"quiet":true}))?;
    if study {
        let mut points=Vec::new();
        let stops=[0.0,low-rest,0.0,high-rest,0.0];
        for k in 0..=80 {
            let part=(k/20).min(3);
            let t=(k-part*20) as f64/20.0;
            let ease=(1.0-(std::f64::consts::PI*t).cos())/2.0;
            points.push(json!([k,stops[part]+(stops[part+1]-stops[part])*ease]));
        }
        run("motion.study",json!({"name":format!("{name} / Compress and extend"),"steps":80,"keys":[{"joint":stroke,"points":points}]}))?;
    }
    let report=run("joint.list",json!({}))?;
    if report["conflicts"].as_array().is_some_and(|v|!v.is_empty()) || report["errors"].as_array().is_some_and(|v|!v.is_empty()) {return Err(invalid("joints",report));}
    if !ground {run("occurrence.ground",json!({"occurrence":format!("{bottom}:1"),"grounded":false}))?;}
    control::progress(1.0,"Assembly ready; animate its Stroke joint or connect its attachment origins");
    if !spring {
        let s=shock.as_ref().unwrap();
        return Ok(json!({"name":name,"assembly":mode,"bodies":bodies.len(),"slider":stroke,"revolute_joints":0,
            "eye_length_limits_mm":[low+2.0*s.offset,high+2.0*s.offset],"neutral_eye_length_mm":rest+2.0*s.offset,
            "attachment_origins":[format!("{name} / Bottom eye attachment"),format!("{name} / Top eye attachment")],
            "checks":checks,"note":"Geometric hydraulic damper with a sliding piston; no hydraulic forces or damping simulation."}));
    }
    Ok(json!({"name":name,"assembly":mode,"eye_length_limits_mm":shock.as_ref().map(|s|[s.low+2.0*s.offset,s.high+2.0*s.offset]),"pitch_profile":profile,"ends":ends,"active_turns":n,"total_turns":n+if ends=="open" {0} else {2},
        "active_pitches_mm":pitches,"compressed_active_pitches_mm":compressed_pitches,"bodies":bodies.len(),
        "half_coils":if spring {halves} else {0},"revolute_joints":if spring {halves+1} else {0},"slider":stroke,"grounded_bottom":ground,
        "attachment_origins":if shock.is_some() {vec![format!("{name} / Bottom eye attachment"),format!("{name} / Top eye attachment")]} else {vec![format!("{name} / Bottom attachment"),format!("{name} / Top attachment")]},
        "seat_height_limits_mm":[low,high],"root_angle_limits_deg":[amin,amax],"checks":checks,
        "note":"Rigid segmented visual motion. Variable pitch is graded per active turn, not a force or progressive coil-contact simulation."}))
}

struct Shock { rest:f64,low:f64,high:f64,offset:f64,stroke:f64,body:f64,rod:f64,eye:f64,pin:f64,width:f64 }
impl Shock {
    fn parse(p:&Value,mode:&str)->Result<Self> {
        let closed=number(p,"closed_eye_length",115.0)?;
        let stroke=number(p,"damper_stroke",40.0)?;
        let body=number(p,"body_diameter",24.0)?;
        let rod=number(p,"rod_diameter",8.0)?;
        let eye=number(p,"eye_diameter",20.0)?;
        let pin=number(p,"pin_diameter",8.0)?;
        let width=number(p,"eye_width",12.0)?;
        if !(10.0..=200.0).contains(&body) || rod<2.0 || rod>body*0.5 {return Err(invalid("rod_diameter","Body diameter must be 10–200 mm; rod 2 mm to half body diameter"));}
        if !(8.0..=100.0).contains(&eye) || pin<2.0 || pin>eye*0.5 || !(4.0..=100.0).contains(&width) {return Err(invalid("pin_diameter","Eye diameter must be 8–100 mm, pin 2 mm to half eye diameter, eye width 4–100 mm"));}
        if stroke<=0.0 || stroke>500.0 || closed>2000.0 {return Err(invalid("damper_stroke","Stroke must be greater than zero and at most 500 mm; closed eye length at most 2000 mm"));}
        let offset=if mode=="coilover" {(closed-number(p,"minimum_height",65.0)?)/2.0} else {eye/2.0+15.0};
        let low=closed-2.0*offset;
        let high=if mode=="coilover" {number(p,"maximum_height",105.0)?} else {low+stroke};
        let rest=if mode=="coilover" {number(p,"rest_height",90.0)?} else {low+number(p,"neutral_extension",25.0)?};
        let length=stroke+0.45*body+2.0*(body*0.05).max(1.0);
        if closed<eye+10.0+length+5.0 || offset<eye/2.0+6.0 {return Err(invalid("closed_eye_length","Increase closed eye length to fit the housing, stroke and mounting eyes"));}
        if high-low>stroke+0.0001 {return Err(invalid("damper_stroke","Damper stroke must cover the full spring height range"));}
        if mode=="coilover" {
            let d=number(p,"mean_diameter",50.0)?; let w=number(p,"wire_diameter",4.0)?;
            if d-w<body+2.0 {return Err(invalid("body_diameter","Spring inside diameter must exceed body diameter by at least 2 mm"));}
            let base=-offset+eye/2.0+5.0;
            if base> -w.max(2.0) || base+length<=0.0 || offset-eye/2.0<w.max(2.0)+1.0 {
                return Err(invalid("closed_eye_length","Eye spacing must leave room for both spring seats and place the lower seat on the damper housing"));
            }
            if low<=-offset+eye/2.0+5.0+length+1.0 {return Err(invalid("minimum_height","Upper spring seat would hit the damper housing; increase minimum spring height or closed eye length"));}
        }
        Ok(Self{rest,low,high,offset,stroke,body,rod,eye,pin,width})
    }
    fn build(&self,name:&str,bodies:&mut Vec<String>,coil:bool,d:f64,w:f64)->Result<()> {
        let cap=self.body*0.15;
        let margin=(self.body*0.05).max(1.0);
        let length=self.stroke+3.0*cap+2.0*margin;
        let base=-self.offset+self.eye/2.0+5.0;
        let top=base+length;
        let piston=base+cap+margin+self.rest-self.low;
        for upper in [false,true] {
            let label=if upper {"Top"} else {"Bottom"};
            let component=format!("{name} / {label}");
            let main=format!("{name} / {}",if upper {"Rod and piston"} else {"Hydraulic housing"});
            let eye_z=if upper {self.rest+self.offset} else {-self.offset};
            run("component.activate",json!({"component":component}))?;
            if upper {
                cylinder(&main,self.rod/2.0,[0.0,0.0,piston],eye_z-self.eye*0.35-piston,"Z","new")?;
                cylinder(&main,self.body*0.4-0.25,[0.0,0.0,piston],cap,"Z","join")?;
            } else {
                cylinder(&main,self.body/2.0,[0.0,0.0,base],length,"Z","new")?;
                cylinder(&main,(self.body*0.2).min(self.eye*0.24),[0.0,0.0,eye_z+self.eye*0.35],base-eye_z-self.eye*0.35+1.0,"Z","join")?;
            }
            cylinder(&main,self.eye/2.0,[0.0,-self.width/2.0,eye_z],self.width,"Y","join")?;
            cylinder(&main,self.eye*0.3,[0.0,-self.width/2.0-1.0,eye_z],self.width+2.0,"Y","cut")?;
            if !upper {
                cylinder(&main,self.body*0.4,[0.0,0.0,base+cap],length-2.0*cap,"Z","cut")?;
                cylinder(&main,self.rod/2.0+0.25,[0.0,0.0,top-cap-0.1],cap+0.2,"Z","cut")?;
            }
            paint(&main,if upper {"#BAC7D2"} else {"#303945"},0.8)?;
            bodies.push(main);
            let bushing=format!("{name} / {label} eye bushing");
            cylinder(&bushing,self.eye*0.3,[0.0,-self.width/2.0-1.0,eye_z],self.width+2.0,"Y","new")?;
            cylinder(&bushing,self.pin/2.0,[0.0,-self.width/2.0-2.0,eye_z],self.width+4.0,"Y","cut")?;
            paint(&bushing,"#69747B",0.7)?;
            bodies.push(bushing);
            if coil {
                let seat=format!("{name} / {label} spring seat");
                let z=if upper {self.rest} else {-w.max(2.0)};
                cylinder(&seat,d/2.0+w,[0.0,0.0,z],w.max(2.0),"Z","new")?;
                cylinder(&seat,if upper {self.rod/2.0} else {self.body/2.0},[0.0,0.0,z-0.1],w.max(2.0)+0.2,"Z","cut")?;
                paint(&seat,"#747F89",0.7)?;
                bodies.push(seat);
            }
        }
        run("component.activate",json!({"component":"root"}))?;
        Ok(())
    }
}
fn cylinder(body:&str,radius:f64,base:[f64;3],height:f64,axis:&str,op:&str)->Result<()> {
    let mut p=json!({"radius":radius,"height":height,"base":base,"axis":axis,"operation":op,"name":format!("{body} / {op}")});
    if op=="new" {p["body_name"]=json!(body);} else {p["targets"]=json!([body]);}
    run("solid.cylinder",p)?; Ok(())
}
fn paint(body:&str,color:&str,metallic:f64)->Result<()> {
    run("appearance.assign",json!({"bodies":[body],"color":color,"pbr":{"metallic":metallic,"roughness":0.25,"dielectric_ior":1.5}}))?;Ok(())
}

impl Guest for Plugin {
    fn execute(entry: String,params: String) -> Result<String> {
        if entry!="create" {return Err(invalid("entry","Only create is provided; animate the native Stroke joint"));}
        let p: Value=serde_json::from_str(&params).map_err(|e|invalid("params",e))?;
        Ok(create(&p)?.to_string())
    }
}
export!(Plugin);
