using System;
using System.IO;
using System.Net;
using System.Diagnostics;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using Forms=System.Windows.Forms;
partial class Bridge {
 static Window widget=null;
 static TextBlock widgetText=null;
 static Forms.NotifyIcon trayIcon=null;
 static bool closing=false;
 static void RestoreMain(){
  if(closing)return;
  win.Show();win.WindowState=WindowState.Normal;win.Activate();
 }
 static void SetTray(){
#if !PREVIEW
  if(!ui.Tray&&trayIcon!=null){trayIcon.Visible=false;trayIcon.Dispose();trayIcon=null;}
  if(ui.Tray&&trayIcon==null){
   var menu=new Forms.ContextMenuStrip();
   menu.Items.Add("Открыть Flux",null,(a,b)=>RestoreMain());
   menu.Items.Add("Измерить пинг",null,(a,b)=>{if(Target!=3||customConfirmed)ManualPing();else RestoreMain();});
   menu.Items.Add("Показать или скрыть виджет",null,(a,b)=>{ui.Widget=!ui.Widget;FillStudio();PersistStudio();});
   menu.Items.Add("Выход",null,(a,b)=>win.Close());
   trayIcon=new Forms.NotifyIcon{Text="Flux Game 1.0.1",Icon=System.Drawing.Icon.ExtractAssociatedIcon(System.Reflection.Assembly.GetExecutingAssembly().Location),ContextMenuStrip=menu,Visible=true};
   trayIcon.DoubleClick+=(a,b)=>RestoreMain();
  }
#endif
 }
 static void RefreshWidget(){
#if !PREVIEW
  if(closing)return;
  bool show=ui.Widget||(inGame&&(activeRule!=null?activeRule.Widget:ui.GameWidget));
  if(!show){if(widget!=null)widget.Hide();return;}
  if(widget==null){
   widgetText=new TextBlock{FontFamily=win.FontFamily,FontWeight=FontWeights.SemiBold};
   widget=new Window{WindowStyle=WindowStyle.None,AllowsTransparency=true,Background=Brushes.Transparent,ShowInTaskbar=false,ShowActivated=false,Topmost=true,ResizeMode=ResizeMode.NoResize,SizeToContent=SizeToContent.WidthAndHeight,
    Content=new Border{Child=widgetText,CornerRadius=new CornerRadius(16),Background=Ink("#F2101116"),BorderThickness=new Thickness(1),BorderBrush=Ink("#60FFFFFF"),Padding=new Thickness(16,10,16,10)}};
   widget.MouseLeftButtonDown+=(a,b)=>{if(b.ClickCount==2){RestoreMain();return;}widget.DragMove();ui.Left=widget.Left;ui.Top=widget.Top;PersistStudio();};
   widget.Closing+=(a,b)=>{if(!closing){b.Cancel=true;widget.Hide();}};
  }
  widgetText.FontSize=ui.WidgetSize;widgetText.Foreground=AccentInk();widget.Opacity=ui.WidgetOpacity/100.0;
  if(widget.IsVisible){DrawHistory();return;}
  widget.Left=Math.Max(SystemParameters.VirtualScreenLeft,Math.Min(ui.Left,SystemParameters.VirtualScreenLeft+SystemParameters.VirtualScreenWidth-220));
  widget.Top=Math.Max(SystemParameters.VirtualScreenTop,Math.Min(ui.Top,SystemParameters.VirtualScreenTop+SystemParameters.VirtualScreenHeight-60));
  DrawHistory();widget.Show();
#endif
 }
 const string repoUrl="https://github.com/maximcheremkhin-beep/flux-game/releases";
 static async void CheckRelease(){
  if(!Btn("CheckRelease").IsEnabled)return;
  Btn("CheckRelease").IsEnabled=false;Label("ReleaseInfo","Проверяю GitHub…");
  try{
   var request=(HttpWebRequest)WebRequest.Create("https://api.github.com/repos/maximcheremkhin-beep/flux-game/releases/latest");
   request.UserAgent="FluxGameCommunity/1.0.1";request.AllowAutoRedirect=false;
   using(var stop=new System.Threading.CancellationTokenSource(10000))
   using(stop.Token.Register(request.Abort))
   using(var response=await request.GetResponseAsync())
   using(var reader=new StreamReader(response.GetResponseStream())){
    var data=json.Deserialize<System.Collections.Generic.Dictionary<string,object>>(await reader.ReadToEndAsync());
    var v=new Version(data["tag_name"].ToString().TrimStart('v'));
    bool newer=v>new Version(1,0,1);
    Label("ReleaseInfo",newer?"Доступна версия "+v+". Откройте релизы для загрузки.":"Установлена актуальная версия.");
    if(newer){Btn("Look").Content="Настройки •";Btn("Look").ToolTip="Доступно обновление "+v+" · Программа";}
   }
  }catch{Label("ReleaseInfo","GitHub недоступен. Повторите проверку позже.");}
  finally{Btn("CheckRelease").IsEnabled=true;}
 }
 static void InitDesktop(){
  Btn("CheckRelease").Click+=(a,b)=>CheckRelease();
  Btn("Releases").Click+=(a,b)=>{try{Process.Start(repoUrl);}catch(Exception e){Error(e);}};
  win.StateChanged+=(a,b)=>{if(trayIcon!=null&&win.WindowState==WindowState.Minimized)win.Hide();};
  win.Closing+=(a,b)=>{closing=true;if(widget!=null)widget.Close();if(trayIcon!=null){trayIcon.Visible=false;trayIcon.Dispose();}};
#if !PREVIEW
  win.Loaded+=(a,b)=>{if(ui.Updates)CheckRelease();};
#endif
 }
}
