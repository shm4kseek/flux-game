using System;
using System.IO;
using System.Diagnostics;
using System.Threading;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using System.Net;
using System.Net.NetworkInformation;
using System.Windows.Controls;

partial class Bridge {
 static bool inGame=false,transition=false;
 static string note="";
 static async Task ChangeMode(bool enter){
  transition=true;note="";inGame=enter;
  try{
   if(enter){
    var errors=new System.Collections.Generic.List<string>();
    try{if(activeRule!=null?activeRule.Zap:File.Exists(Path.Combine(gameDir,"start-zapret.flag")))StartZapret();}catch(Exception e){errors.Add(e.Message);}
    if(cfg.Kind!=2&&(activeRule!=null?activeRule.Chat:cfg.OpenChat)&&!Running("ChatGPT"))await QuickChat();
    try{if(cfg.Kind!=2&&(activeRule!=null?activeRule.Browser:cfg.LaunchBrowser))BrowserAction(true,false);}catch(Exception e){errors.Add(e.Message);}
    note=String.Join(" · ",errors);
   }
   RestartPing();
   if(IsGlobal()&&note.Length==0)note="Проверьте системный прокси";
  }catch(Exception e){note=e.Message;}
  finally{transition=false;}
  await Update();
 }
}
