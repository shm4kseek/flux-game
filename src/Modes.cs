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
 static bool scanning;
 static void ShowMode(string name){
  watch.mode=name;
  foreach(string key in new[]{"Normal","Auto","Play"}){
   Btn(key).Background=Ink(key==name?(palette==4?"#F5F5F5":"#DCF4FFFF"):"#00FFFFFF");
   Btn(key).Foreground=Ink(palette==4?(key==name?"#121212":"#EAEAEA"):(key==name?"#102740":"#E5F3FF"));
  }
 }
 static async Task Scan(){
  if(scanning||transition)return;
  scanning=true;
  try{
   string game=watch.mode=="Auto"?await Task.Run(()=>Detect()):"";
   var now=DateTime.UtcNow;
   bool want=watch.Want(game,now);
   string line=watch.mode=="Normal"?"Обычный режим · маршруты без изменений":watch.mode=="Play"?"Игровой режим":game.Length>0?"Игра · "+game:want?"Ожидание выхода · "+Math.Ceiling((watch.until-now).TotalSeconds)+" с":"Авто · жду запуска игры";
   string next=want&&watch.mode=="Auto"?(game.Length==0?ruleGame:game.Split(',')[0]):"";
   if(want!=inGame||ruleGame!=next){
    ruleGame=next;rules.TryGetValue(next,out activeRule);
    PingInterval();await ChangeMode(want);RefreshWidget();
   }
   if(watch.mode=="Normal")line="Обычный режим";
   Label("ModeInfo",line+(note.Length>0?"   ·   "+note:inGame?"   ·   Профиль активен":watch.mode=="Normal"?"   ·   Маршруты без изменений":""),note.Length>0?amber:dim);
  }catch(Exception e){Label("ModeInfo",e.Message,amber);}
  finally{scanning=false;}
 }
 static void InitModes(){
  InitRules();
  if(File.Exists(gameFile))try{games=new HashSet<string>(File.ReadAllLines(gameFile),StringComparer.OrdinalIgnoreCase);}catch{}
  Btn("EditGames").Click+=(o,e)=>GameList(true);
  Btn("SaveGames").Click+=(o,e)=>SaveGames();
  Btn("CancelGames").Click+=(o,e)=>GameList(false);
  ShowMode(cfg.AutoMode?"Auto":"Normal");
  foreach(string k in new[]{"Normal","Play","Auto"}){var key=k; Btn(key).Click+=async(o,e)=>{if(transition||scanning)return;note="";ShowMode(key);await Scan();};}
  var poll=new DispatcherTimer{Interval=TimeSpan.FromSeconds(cfg.Poll)};
  poll.Tick+=async(o,e)=>{poll.Interval=TimeSpan.FromSeconds(cfg.Poll);await Scan();};
#if !PREVIEW
  poll.Start();
#else
  TestWatch();GameList(true);GameList(false);
#endif
 }
}
