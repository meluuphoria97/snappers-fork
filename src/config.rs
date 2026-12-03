use std::fs;
use std::path::{Path,PathBuf};
use anyhow::{Context,Result};
use chrono::Local;
use directories::{ProjectDirs,UserDirs};
use serde::Deserialize;
use smithay_client_toolkit::seat::keyboard::{Keysym,Modifiers};
use crate::theme::{Rgba,Theme};
#[derive(Debug,Clone)] pub struct AppConfig {pub screenshot_path:Option<String>,pub keymap:Keymap,pub theme:Theme,pub panel_radius:f64,pub persist_selection:bool}
#[derive(Debug,Clone)] pub struct Keymap {pub confirm:Vec<KeyBinding>,pub copy_only:Vec<KeyBinding>,pub cancel:Vec<KeyBinding>,pub toggle_pointer:Vec<KeyBinding>,pub move_left:Vec<KeyBinding>,pub move_right:Vec<KeyBinding>,pub move_up:Vec<KeyBinding>,pub move_down:Vec<KeyBinding>,pub resize_left:Vec<KeyBinding>,pub resize_right:Vec<KeyBinding>,pub resize_up:Vec<KeyBinding>,pub resize_down:Vec<KeyBinding>,pub next_output:Vec<KeyBinding>,pub previous_output:Vec<KeyBinding>}
#[derive(Debug,Clone,PartialEq,Eq)] pub struct KeyBinding {pub ctrl:bool,pub alt:bool,pub shift:bool,pub logo:bool,pub key:Keysym}
#[derive(Debug,Default,Deserialize)] struct FileConfig {screenshot_path:Option<Option<String>>,keymap:Option<FileKeymap>,theme:Option<FileThemeConfig>,panel_radius:Option<f64>,persist_selection:Option<bool>}
#[derive(Debug,Default,Deserialize)] struct FileThemeConfig {name:Option<String>,flavor:Option<String>,colors:Option<FileThemeColors>}
#[derive(Debug,Default,Deserialize)] struct FileThemeColors {panel_bg:Option<String>,panel_border:Option<String>,text:Option<String>,text_dim:Option<String>,badge_bg:Option<String>,badge_text:Option<String>,accent:Option<String>,dim_mask:Option<String>}
#[derive(Debug,Default,Deserialize)] struct FileKeymap {confirm:Option<Vec<String>>,copy_only:Option<Vec<String>>,cancel:Option<Vec<String>>,toggle_pointer:Option<Vec<String>>,move_left:Option<Vec<String>>,move_right:Option<Vec<String>>,move_up:Option<Vec<String>>,move_down:Option<Vec<String>>,resize_left:Option<Vec<String>>,resize_right:Option<Vec<String>>,resize_up:Option<Vec<String>>,resize_down:Option<Vec<String>>,next_output:Option<Vec<String>>,previous_output:Option<Vec<String>>}
impl AppConfig {
 pub fn load()->Result<Self>{let p=config_path()?;if !p.exists(){return Ok(Self::default())}let raw=fs::read_to_string(&p).with_context(||format!("failed to read config at {}",p.display()))?;let f:FileConfig=toml::from_str(&raw).with_context(||format!("failed to parse config at {}",p.display()))?;Self::from_file(f)}
 fn from_file(f:FileConfig)->Result<Self>{let d=Keymap::default();let k=f.keymap.unwrap_or_default();let t=f.theme.unwrap_or_default();let colors=t.colors.unwrap_or_default();let mut theme=crate::theme::resolve_theme(t.name.as_deref(),t.flavor.as_deref())?;
 macro_rules! color {($field:ident)=>{if let Some(v)=colors.$field{theme.$field=Rgba::parse_hex(&v)?;}}}
 color!(panel_bg);color!(panel_border);color!(text);color!(text_dim);color!(badge_bg);color!(badge_text);color!(accent);color!(dim_mask);
 let radius=f.panel_radius.unwrap_or(8.0);anyhow::ensure!(radius.is_finite()&&(0.0..=64.0).contains(&radius),"panel_radius must be between 0 and 64");
 Ok(Self{screenshot_path:f.screenshot_path.unwrap_or_else(||Some(default_screenshot_pattern())),theme,panel_radius:radius,persist_selection:f.persist_selection.unwrap_or(true),keymap:Keymap{
 confirm:parse_bindings(k.confirm,d.confirm)?,copy_only:parse_bindings(k.copy_only,d.copy_only)?,cancel:parse_bindings(k.cancel,d.cancel)?,toggle_pointer:parse_bindings(k.toggle_pointer,d.toggle_pointer)?,
 move_left:parse_bindings(k.move_left,d.move_left)?,move_right:parse_bindings(k.move_right,d.move_right)?,move_up:parse_bindings(k.move_up,d.move_up)?,move_down:parse_bindings(k.move_down,d.move_down)?,
 resize_left:parse_bindings(k.resize_left,d.resize_left)?,resize_right:parse_bindings(k.resize_right,d.resize_right)?,resize_up:parse_bindings(k.resize_up,d.resize_up)?,resize_down:parse_bindings(k.resize_down,d.resize_down)?,
 next_output:parse_bindings(k.next_output,d.next_output)?,previous_output:parse_bindings(k.previous_output,d.previous_output)?}})}
 pub fn resolve_output_path(&self,o:Option<&Path>)->Result<Option<PathBuf>>{if let Some(p)=o{return Ok(Some(p.to_path_buf()))}let Some(p)=&self.screenshot_path else{return Ok(None)};Ok(Some(PathBuf::from(Local::now().format(&expand_tilde(p)).to_string())))}
}
impl Default for AppConfig {fn default()->Self{Self{screenshot_path:Some(default_screenshot_pattern()),keymap:Keymap::default(),theme:Theme::default(),panel_radius:8.0,persist_selection:true}}}
impl Default for Keymap {fn default()->Self{Self{confirm:vec![binding("Return"),binding("space")],copy_only:vec![binding("Ctrl+C")],cancel:vec![binding("Escape")],toggle_pointer:vec![binding("p")],move_left:vec![binding("Left")],move_right:vec![binding("Right")],move_up:vec![binding("Up")],move_down:vec![binding("Down")],resize_left:vec![binding("Shift+Left")],resize_right:vec![binding("Shift+Right")],resize_up:vec![binding("Shift+Up")],resize_down:vec![binding("Shift+Down")],next_output:vec![binding("Tab")],previous_output:vec![binding("Shift+Tab")]}}}
impl KeyBinding {pub fn matches(&self,k:Keysym,m:Modifiers)->bool{self.key==k&&self.ctrl==m.ctrl&&self.alt==m.alt&&self.shift==m.shift&&self.logo==m.logo}}
pub fn config_path()->Result<PathBuf>{let d=ProjectDirs::from("io","github","snappers").context("could not resolve XDG project directories")?;Ok(d.config_dir().join("config.toml"))}
pub fn selection_path()->Result<PathBuf>{let d=ProjectDirs::from("io","github","snappers").context("could not resolve XDG project directories")?;Ok(d.config_dir().join("selection.toml"))}
pub fn load_selection()->Option<(String,crate::geometry::Rect)>{#[derive(Deserialize)]struct Saved{output:String,x:i32,y:i32,width:i32,height:i32}let s:Saved=toml::from_str(&fs::read_to_string(selection_path().ok()?).ok()?).ok()?;(s.width>0&&s.height>0).then_some((s.output,crate::geometry::Rect::new(s.x,s.y,s.width,s.height)))}
pub fn save_selection(output:&str,r:crate::geometry::Rect)->Result<()>{let p=selection_path()?;if let Some(d)=p.parent(){fs::create_dir_all(d)?}let data=format!("output = {}\nx = {}\ny = {}\nwidth = {}\nheight = {}\n",toml::Value::String(output.into()),r.x,r.y,r.width,r.height);let tmp=p.with_extension("toml.tmp");fs::write(&tmp,data)?;fs::rename(tmp,p)?;Ok(())}
pub fn default_screenshot_pattern()->String{let b=UserDirs::new().and_then(|d|d.picture_dir().map(Path::to_path_buf)).unwrap_or_else(||PathBuf::from("~/Pictures"));b.join("Screenshots").join("Screenshot from %Y-%m-%d %H-%M-%S.png").to_string_lossy().into_owned()}
fn parse_bindings(r:Option<Vec<String>>,d:Vec<KeyBinding>)->Result<Vec<KeyBinding>>{let Some(r)=r else{return Ok(d)};r.into_iter().map(|s|parse_binding(&s)).collect()}
fn binding(s:&str)->KeyBinding{parse_binding(s).expect("default binding must parse")}
fn parse_binding(s:&str)->Result<KeyBinding>{let(mut ctrl,mut alt,mut shift,mut logo)=(false,false,false,false);let mut key=None;for p in s.split('+'){let t=p.trim();match t.to_ascii_lowercase().as_str(){"ctrl"|"control"=>ctrl=true,"alt"=>alt=true,"shift"=>shift=true,"super"|"logo"|"meta"=>logo=true,_=>key=Some(parse_keysym(t)?)}}Ok(KeyBinding{ctrl,alt,shift,logo,key:key.context("binding is missing a key")?})}
fn parse_keysym(s:&str)->Result<Keysym>{Ok(match s.trim().to_ascii_lowercase().as_str(){"escape"|"esc"=>Keysym::Escape,"return"|"enter"=>Keysym::Return,"space"=>Keysym::space,"tab"=>Keysym::Tab,"left"=>Keysym::Left,"right"=>Keysym::Right,"up"=>Keysym::Up,"down"=>Keysym::Down,"c"=>Keysym::c,"p"=>Keysym::p,_=>anyhow::bail!("unsupported keysym: {s}")})}
fn expand_tilde(s:&str)->String{if !s.starts_with("~/"){return s.to_owned()}let h=std::env::var("HOME").unwrap_or_else(|_|"~".into());format!("{h}/{}",&s[2..])}
#[cfg(test)]mod tests{use super::*;#[test]fn persistent_selection_enabled_by_default(){assert!(AppConfig::default().persist_selection)}}
