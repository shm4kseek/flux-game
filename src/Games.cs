using System;
using System.IO;
using System.Linq;
using System.Diagnostics;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;
using System.Collections.Generic;
using System.Threading.Tasks;
partial class Bridge {
 static string gameFile=Path.Combine(gameDir,"games.txt");
 static readonly string[] defaults={"GTA5","GTA5_Enhanced","cs2","csgo","RustClient","Rust","aces","Steep","GeoGuessr","SOS OPS","SC2_x64","RobloxPlayerBeta","FortniteClient-Win64-Shipping","VALORANT-Win64-Shipping","dota2","Overwatch","r5apex","RainbowSix","RainbowSix_DX11","Minecraft.Windows","RocketLeague","TslGame","League of Legends","DeadByDaylight-Win64-Shipping","EscapeFromTarkov","Cyberpunk2077","enshrouded","eldenring","ForzaHorizon5","WorldOfTanks","WorldOfWarships"};
 static HashSet<string> games=new HashSet<string>(defaults,StringComparer.OrdinalIgnoreCase);
 static string Detect(){
  var found=new List<string>();
  int session;using(var current=Process.GetCurrentProcess())session=current.SessionId;
  foreach(var p in Process.GetProcesses())using(p){
   try{if(games.Contains(p.ProcessName)&&p.SessionId==session)found.Add(p.ProcessName);}catch{}
  }
  return String.Join(", ",found.Distinct(StringComparer.OrdinalIgnoreCase).OrderBy(n=>n,StringComparer.OrdinalIgnoreCase).Take(3));
 }
 static void GameList(bool show){
  El<Border>("Library").Visibility=show?Visibility.Visible:Visibility.Collapsed;
  El<ScrollViewer>("Body").IsEnabled=!show;
  if(show){El<System.Windows.Controls.CheckBox>("AutoZap").IsChecked=File.Exists(Path.Combine(gameDir,"start-zapret.flag"));
   El<TextBox>("Names").Text=String.Join(Environment.NewLine,games.OrderBy(x=>x));
   BeginRules();El<TextBox>("Names").Focus();
  }else working=null;
 }
 static string[] GameNames(){   return El<TextBox>("Names").Text.Split(new[]{'\r','\n',',',';'},StringSplitOptions.RemoveEmptyEntries).Select(n=>n.Trim()).Where(n=>n.Length>0).Select(n=>n.EndsWith(".exe",StringComparison.OrdinalIgnoreCase)?n.Substring(0,n.Length-4):n).ToArray();}
 static void SaveGames(){
  try{
   var list=GameNames();
   if(list.Any(n=>n.Length==0||n.IndexOfAny(Path.GetInvalidFileNameChars())>=0)||list.Length==0) throw new Exception("Укажите хотя бы одно имя процесса без пути.");
   Directory.CreateDirectory(gameDir);SaveRules(list);File.WriteAllLines(gameFile,list);var flag=Path.Combine(gameDir,"start-zapret.flag");if(El<System.Windows.Controls.CheckBox>("AutoZap").IsChecked==true)File.WriteAllText(flag,"1");else if(File.Exists(flag))File.Delete(flag);
   games=new HashSet<string>(list,StringComparer.OrdinalIgnoreCase);GameList(false);
  }catch(Exception e){Error(e);}
 }
 class Watch{
  public string mode="Normal";
  public DateTime until=DateTime.MinValue;
  public bool Want(string game,DateTime now){
   if(mode!="Auto"){until=DateTime.MinValue;return mode=="Play";}
   if(game.Length>0){until=now.AddSeconds(cfg.Delay);return true;}
   return now<until;
  }
 }
 static Watch watch=new Watch();
 static void TestWatch(){
  var w=new Watch();cfg.Delay=15;var t=DateTime.UtcNow;
  if(w.Want("GTA5",t))throw new Exception("normal");
  w.mode="Auto";
  if(w.Want("",t)||!w.Want("GTA5",t)||!w.Want("",t.AddSeconds(13))||!w.Want("cs2",t.AddSeconds(14))||w.Want("",t.AddSeconds(30)))throw new Exception("auto");
  w.mode="Play";if(!w.Want("",t))throw new Exception("play");
 }
}
