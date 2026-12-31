using System;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Diagnostics;
using System.Net.Sockets;
using Microsoft.Win32;
partial class Bridge {
 static bool IsGlobal(){
  using(var k=Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Internet Settings"))
   return k!=null&&(Convert.ToInt32(k.GetValue("ProxyEnable",0))!=0||!String.IsNullOrEmpty(k.GetValue("AutoConfigURL","").ToString()));
 }
 static void ChatLaunch(bool unused=true){
  try{
   if(Running("ChatGPT"))throw new Exception("Полностью закройте ChatGPT перед сменой прокси.");
   if(!File.Exists(cfg.Chat))throw new Exception("Укажите приложение ChatGPT в подключениях.");
   if(!Ready(true))throw new Exception("Проверьте HTTP-порт локального прокси.");
   string proxy="http://127.0.0.1:"+cfg.HttpPort;
   var info=new ProcessStartInfo(cfg.Chat,"--proxy-server="+proxy){UseShellExecute=false};
   foreach(var key in new[]{"HTTP_PROXY","HTTPS_PROXY","ALL_PROXY"})info.EnvironmentVariables[key]=proxy;
   info.EnvironmentVariables["NO_PROXY"]="localhost,127.0.0.1,::1";
   info.EnvironmentVariables["NODE_USE_ENV_PROXY"]="1";
   Process.Start(info);
  }catch(Exception e){MessageBox.Show(e.Message,"ChatGPT · "+cfg.Name);}
 }
 static void BrowserAction(bool proxy,bool chat){
  if(!File.Exists(cfg.Browser))throw new Exception("Укажите Chrome или Edge в подключениях.");
  if(proxy&&!Ready())throw new Exception("Проверьте профиль "+cfg.Name+" и локальный порт "+Protocol+".");
  string endpoint=cfg.UseHttp?"http://127.0.0.1:"+cfg.HttpPort:"socks5://127.0.0.1:"+cfg.SocksPort;
  string dir=Path.Combine(gameDir,proxy?"BrowserProxy":"BrowserDirect");
  string args="--user-data-dir=\""+dir+"\" --no-first-run "+(proxy?"--proxy-server="+endpoint:"--no-proxy-server")+(chat?" https://chatgpt.com/":"");
  Process.Start(new ProcessStartInfo(cfg.Browser,args){UseShellExecute=false});
 }
 static bool editingChat,loadingAction;
 static string browserDraft,chatDraft;
 static bool editDesktop;
 static ComboBox ModeBox {get{return El<ComboBox>("ActionMode");}}
 static void SetButtons(){
  Label("ChromeText",cfg.BrowserButton);
  if(!chatBusy)Label("QuickChatText",cfg.ChatButton);
  Btn("Chrome").IsEnabled=cfg.Kind!=2||cfg.BrowserActionId==1;
  Btn("QuickChat").IsEnabled=!chatBusy&&(cfg.Kind!=2||cfg.ChatActionId==2);
  Btn("Chrome").ToolTip=cfg.BrowserActionId==1?"Отдельный профиль без прокси":"Браузер через "+cfg.Name;
  Btn("QuickChat").ToolTip=cfg.ChatActionId==0?"Приложение через "+cfg.Name:cfg.ChatActionId==1?"Сайт через "+cfg.Name:"Сайт без прокси браузера";
 }
 static void ButtonStatus(bool ready,bool http){
  string proxy=cfg.Name+" · "+Protocol+(ready?" доступен":" недоступен");
  string web=cfg.Kind==2?"Прокси не настроен":proxy;
  Label("Socks",cfg.BrowserActionId==1?"Без прокси · отдельный профиль":web,cfg.BrowserActionId==1?dim:ready?green:amber);
  string text=cfg.ChatActionId==0?"Приложение · "+(cfg.Kind==2?"прокси не настроен":cfg.Name+" · "+(http?"HTTP-порт открыт":"HTTP недоступен")):
    cfg.ChatActionId==1?"Сайт · "+web:"Сайт · без прокси браузера";
  Label("ChatStatus",text,cfg.ChatActionId==2?dim:(cfg.ChatActionId==0?http:ready)?green:amber);
 }
 static void ReadPath(){
  string path=El<TextBox>("ActionFile").Text.Trim().Trim('"');
  if(editDesktop)chatDraft=path;else browserDraft=path;
 }
 static void DisplayAction(){
  int id=ModeBox.SelectedIndex;
  editDesktop=editingChat&&id==0;
  bool direct=editingChat?id==2:id==1;
  Label("ActionFileLabel",editDesktop?"Приложение ChatGPT (.exe)":"Общий браузер для сайтов и вкладок (.exe)");
  El<TextBox>("ActionFile").Text=editDesktop?chatDraft:browserDraft;
  Label("ActionHint",direct?"Используется отдельный профиль браузера без прокси. Системный VPN может влиять на маршрут.":
    cfg.Kind==2?"Для этого действия выберите профиль с локальным прокси в «Подключениях».":editDesktop?
    cfg.Name+" · HTTP · 127.0.0.1:"+cfg.HttpPort+". Уже запущенное приложение сохранит свой маршрут.":
    cfg.Name+" · "+Protocol+" · 127.0.0.1:"+(cfg.UseHttp?cfg.HttpPort:cfg.SocksPort)+". Перед сменой прокси закройте отдельные окна браузера.",dim);
 }
 static void Panel(bool show,bool chat=false){
  El<Border>("Apps").Visibility=show?Visibility.Visible:Visibility.Collapsed;
  El<ScrollViewer>("Body").IsEnabled=!show;
  if(!show)return;
  loadingAction=true;editingChat=chat;browserDraft=cfg.Browser;chatDraft=cfg.Chat;
  Label("AppHeading",chat?"КНОПКА CHATGPT":"КНОПКА БРАУЗЕРА");
  El<TextBox>("ActionTitle").Text=chat?cfg.ChatButton:cfg.BrowserButton;
  ModeBox.ItemsSource=chat?new[]{"Приложение Windows через прокси","Сайт через прокси","Сайт без прокси браузера"}:
   new[]{"Отдельный профиль через прокси","Отдельный профиль без прокси"};
  ModeBox.SelectedIndex=chat?cfg.ChatActionId:cfg.BrowserActionId;
  loadingAction=false;DisplayAction();Btn("Dismiss").Focus();
 }
 static Options ActionOptions(){
  ReadPath();
  var next=json.Deserialize<Options>(json.Serialize(cfg));
  string title=El<TextBox>("ActionTitle").Text.Trim();
  if(title.Length==0)title="Открыть";
  if(editingChat){next.ChatButton=title;next.ChatActionId=ModeBox.SelectedIndex;}
  else{next.BrowserButton=title;next.BrowserActionId=ModeBox.SelectedIndex;}
  if(editDesktop)next.Chat=chatDraft;else next.Browser=browserDraft;
  Validate(next);
  string file=editDesktop?next.Chat:next.Browser;
  if(file.Length>0&&!File.Exists(file))throw new Exception("Файл не найден. Укажите путь через «Обзор».");
  return next;
 }
 static void LaunchWeb(bool chat){
  try{BrowserAction(chat?cfg.ChatActionId==1:cfg.BrowserActionId==0,chat);}
  catch(Exception e){Error(e);}
 }
 static void BindPanel(){
  Btn("Chrome").Click+=(o,e)=>LaunchWeb(false);
  Btn("QuickChat").Click+=async(o,e)=>{if(cfg.ChatActionId==0)await QuickChat();else LaunchWeb(true);};
  Btn("ChromeSettings").Click+=(o,e)=>Panel(true);
  Btn("QuickChatSettings").Click+=(o,e)=>Panel(true,true);
  Btn("Dismiss").Click+=(o,e)=>Panel(false);
  ModeBox.SelectionChanged+=(o,e)=>{if(!loadingAction){ReadPath();DisplayAction();}};
  Btn("PickAction").Click+=(o,e)=>{
   var d=new OpenFileDialog{Filter="Приложение (*.exe)|*.exe",CheckFileExists=true};
   if(d.ShowDialog(win)==true)El<TextBox>("ActionFile").Text=d.FileName;
  };
  Btn("SaveAction").Click+=async(o,e)=>{
   try{
    if(chatBusy||connecting)throw new Exception("Дождитесь окончания подключения.");
    var next=ActionOptions();
    Directory.CreateDirectory(gameDir);File.WriteAllText(settingsFile,json.Serialize(next));
    cfg=next;Panel(false);SetButtons();await Update();
   }catch(Exception ex){Error(ex);}
  };
 }
}
