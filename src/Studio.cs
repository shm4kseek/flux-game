using System;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using Microsoft.Win32;
using Forms=System.Windows.Forms;
partial class Bridge {
 public class StylePack {
  public int Format=1,Theme=4,Mask=31,Radius=34,Frost=60,Blur=14,Light=100,WallBlur=0,WidgetSize=15,WidgetOpacity=92,TickRate=15;
  public bool Wide=true,Motion=true,Chart=true,Stats=true,Compact=false,Animate=true,Drag=true;
  public string Accent="#83EBD3";
 }
 public class Studio:StylePack {
  public bool Tray=false,Updates=false,Widget=false,GameWidget=false;
  public string Wallpaper="";
  public double Left=24,Top=24;
 }
 static Studio ui=new Studio();
 static readonly string studioFile=Path.Combine(gameDir,"studio.json");
 static readonly string[] switches="Chart Stats Compact Animate Drag Widget GameWidget Tray Updates".Split(' ');
 static bool filling,studioReady;
 static BitmapSource paper;
 static Brush AccentInk(){return Ink(ui.Accent);}
 static void ValidatePack(StylePack p){
  if(p==null||p.Format!=1||p.Theme<0||p.Theme>=titles.Length||p.Mask<0||p.Mask>63||
     p.Radius<14||p.Radius>56||p.Frost<0||p.Frost>100||p.Blur<0||p.Blur>24||
     p.Light<20||p.Light>100||p.WallBlur<0||p.WallBlur>35||p.TickRate<5||p.TickRate>300||
     p.WidgetSize<12||p.WidgetSize>26||p.WidgetOpacity<40||p.WidgetOpacity>100||
     !System.Text.RegularExpressions.Regex.IsMatch(p.Accent??"",@"^#[0-9a-fA-F]{6}$"))
   throw new Exception("Проверьте файл настроек Flux 1.0.");
 }
 static void CopyPack(StylePack from,StylePack to){
  foreach(var f in typeof(StylePack).GetFields())f.SetValue(to,f.GetValue(from));
 }
 static void CapturePack(){
  ui.Theme=palette;ui.Mask=LayoutMask();ui.Motion=moving;ui.Wide=El<CheckBox>("WideType").IsChecked==true;
  foreach(string n in new[]{"Radius","Frost","Blur","Light"})typeof(StylePack).GetField(n).SetValue(ui,(int)El<Slider>(n).Value);
 }
 static void PersistStudio(){
#if !PREVIEW
  if(!studioReady)return;
  try{CapturePack();Directory.CreateDirectory(gameDir);File.WriteAllText(studioFile,json.Serialize(ui));}
  catch(Exception e){Error(e);}
#endif
 }
 static void LoadStudio(){
  ui.TickRate=cfg.PingEvery;
#if !PREVIEW
  try{
   if(File.Exists(studioFile)){
    var restored=json.Deserialize<Studio>(File.ReadAllText(studioFile));ValidatePack(restored);ui=restored;
   }
   if(!String.IsNullOrEmpty(ui.Wallpaper))ReadPaper(ui.Wallpaper);
  }catch{ui.Wallpaper="";}
#endif
 }
 static void ReadPaper(string file){
  if(!System.Text.RegularExpressions.Regex.IsMatch(file,@"^[A-Za-z]:[\\/]")||new FileInfo(file).Length>32000000)throw new Exception("Выберите локальный PNG или JPEG до 32 МБ.");
  var b=new BitmapImage();
  using(var f=File.OpenRead(file)){
   var frame=BitmapFrame.Create(f,BitmapCreateOptions.DelayCreation,BitmapCacheOption.None);
   if(frame.PixelWidth<1||frame.PixelHeight<1||(long)frame.PixelWidth*frame.PixelHeight>50000000)throw new Exception("Слишком большое изображение.");
   f.Position=0;b.BeginInit();b.CacheOption=BitmapCacheOption.OnLoad;
   if(frame.PixelWidth>=frame.PixelHeight)b.DecodePixelWidth=Math.Min(1600,frame.PixelWidth);
   else b.DecodePixelHeight=Math.Min(1600,frame.PixelHeight);
   b.StreamSource=f;b.EndInit();
  }
  b.Freeze();paper=b;ui.Wallpaper=file;
 }
 static void Tab(string tab){
  foreach(var n in new[]{"Look","Monitor","System"}){
   Visible("Page"+n,n==tab);
   Btn("Tab"+n).Background=Ink(n==tab?"#FFFFFFFF":"#11FFFFFF");
   Btn("Tab"+n).Foreground=Ink(n==tab?"#101216":"#FFFFFF");
  }
  Visible("ResetLook",tab=="Look");
  El<ScrollViewer>("SettingsScroll").ScrollToTop();
 }
 static void TouchStudio(){
  if(filling)return;
  var tide=El<Image>("Tide");
  tide.Stretch=paper==null?Stretch.Fill:Stretch.UniformToFill;
  tide.Source=paper??cache[palette,0];
  tide.Effect=ui.WallBlur==0?null:new System.Windows.Media.Effects.BlurEffect{Radius=ui.WallBlur};
  foreach(var t in textures)t.ImageSource=tide.Source;
  var accent=AccentInk();win.Resources["HueDCF5FF"]=accent;
  Btn("Accent").BorderBrush=AccentInk();
  Btn("Accent").Content="Цвет "+ui.Accent;
  win.Resources["HueA3DAFF"]=AccentInk();
  El<TextBlock>("PingValue").Foreground=AccentInk();
  Visible("Trend",ui.Chart&&!ui.Compact);Visible("Metrics",ui.Stats);
  Visible("Shortcuts",!ui.Compact);
  Visible("Advice",!ui.Compact&&(LayoutMask()&16)!=0);
  Visible("Services",!ui.Compact&&(LayoutMask()&11)!=0);
  El<Grid>("Hero").MinHeight=ui.Compact?82:142;
  win.MinHeight=360;
  bool full=!ui.Compact||new[]{"Settings","Help","Apps","Library","Prefs"}.Any(n=>El<Border>(n).Visibility==Visibility.Visible);
  win.Height=Math.Min(SystemParameters.WorkArea.Height,full?820:472);
  if(win.IsLoaded&&win.WindowState==WindowState.Normal&&win.Top+win.Height>SystemParameters.WorkArea.Bottom)
   win.Top=Math.Max(SystemParameters.WorkArea.Top,SystemParameters.WorkArea.Bottom-win.Height);
  if(studioReady){PingInterval();DrawHistory();RefreshWidget();SetTray();}
 }
 static string[] studioSliders={"WallBlur","WidgetOpacity","WidgetSize","TickRate"};
 static void FillStudio(){
  filling=true;
  foreach(string n in switches)El<CheckBox>("Ui"+n).IsChecked=(bool)typeof(Studio).GetField(n).GetValue(ui);
  foreach(string n in studioSliders){
   int v=(int)typeof(Studio).GetField(n).GetValue(ui);
   El<Slider>(n).Value=v;Label(n+"Value",v.ToString());
  }
  filling=false;TouchStudio();
 }
 static void ApplyPack(StylePack p){
  ValidatePack(p);CopyPack(p,ui);
  Typography(p.Wide);LayoutTiles(p.Mask);SetLook(p.Theme,p.Radius,p.Frost,p.Motion,p.Blur,p.Light,win.Topmost);
  FillStudio();
 }
 static void BindStudio(){
  foreach(string tab in new[]{"Look","System","Monitor"}){
   string t=tab;Btn("Tab"+t).Click+=(a,b)=>Tab(t);
  }
  Tab("Look");
  foreach(string key in switches){
   string n=key;
   El<CheckBox>("Ui"+n).Click+=(a,b)=>{
    typeof(Studio).GetField(n).SetValue(ui,El<CheckBox>("Ui"+n).IsChecked==true);
    TouchStudio();
   };
  }
  foreach(string key in studioSliders){
   string n=key;
   El<Slider>(n).ValueChanged+=(a,b)=>{
    if(filling)return;
    int v=(int)El<Slider>(n).Value;Label(n+"Value",v.ToString());
    typeof(Studio).GetField(n).SetValue(ui,v);TouchStudio();
   };
  }
  Btn("Accent").ToolTip="Цвет графика, виджета и переключателей";
  Btn("Accent").Click+=(a,b)=>{
   using(var picker=new Forms.ColorDialog{FullOpen=true,Color=System.Drawing.ColorTranslator.FromHtml(ui.Accent)}){
    if(picker.ShowDialog()!=Forms.DialogResult.OK)return;
    ui.Accent=String.Format("#{0:X2}{1:X2}{2:X2}",picker.Color.R,picker.Color.G,picker.Color.B);TouchStudio();
   }
  };
  Btn("Wall").Click+=(a,b)=>{try{
   var d=new OpenFileDialog{Filter="PNG, JPEG|*.jpg;*.jpeg;*.png"};
   if(d.ShowDialog(win)==true){ReadPaper(d.FileName);TouchStudio();}
  }catch(Exception e){Error(e);}};
  Btn("ClearWall").Click+=(a,b)=>{paper=null;ui.Wallpaper="";TouchStudio();};
  Btn("ExportStyle").Click+=(a,b)=>{try{
   var d=new SaveFileDialog{Filter="Flux JSON|*.json",FileName="Flux-style.json"};
   if(d.ShowDialog(win)!=true)return;
   CapturePack();var p=new StylePack();CopyPack(ui,p);File.WriteAllText(d.FileName,json.Serialize(p));
  }catch(Exception e){Error(e);}};
  Btn("ImportStyle").Click+=(a,b)=>{try{
   var d=new OpenFileDialog{Filter="Flux JSON|*.json"};if(d.ShowDialog(win)!=true)return;
   if(new FileInfo(d.FileName).Length>16384)throw new Exception("Слишком большой файл.");
   var data=File.ReadAllText(d.FileName);
   if(!data.Contains("\"Format\""))throw new Exception("Выберите файл оформления Flux.");
   ApplyPack(json.Deserialize<StylePack>(data));Tab("Look");
  }catch(Exception e){Error(e);}};
  foreach(var name in new[]{"Settings","Help","Library","Prefs","Apps"}){
   var panel=El<Border>(name);
   panel.IsVisibleChanged+=(a,b)=>{
    if(!studioReady)return;
    if(ui.Compact)TouchStudio();
    if(panel.IsVisible&&ui.Animate)panel.BeginAnimation(UIElement.OpacityProperty,new DoubleAnimation(.25,1,TimeSpan.FromMilliseconds(165)){FillBehavior=FillBehavior.Stop});
   };
  }
  win.AddHandler(System.Windows.Controls.Primitives.ButtonBase.ClickEvent,new RoutedEventHandler((a,b)=>{
   var c=b.OriginalSource as CheckBox;
   if(c==null||!ui.Animate)return;
   var dot=c.Template.FindName("dot",c) as FrameworkElement;if(dot==null)return;
   var tr=new TranslateTransform();dot.RenderTransform=tr;
   tr.BeginAnimation(TranslateTransform.XProperty,new DoubleAnimation(c.IsChecked==true?-12:12,0,TimeSpan.FromMilliseconds(160)));
  }),true);
  foreach(string n in new[]{"Services","Latency"}){
   var card=El<Border>(n);
   Point start=new Point();bool tracking=false;
   card.PreviewMouseLeftButtonDown+=(a,b)=>{
    start=b.GetPosition(win);tracking=ui.Drag&&b.GetPosition(card).Y<35&&b.GetPosition(card).X<card.ActualWidth-265;
   };
   card.PreviewMouseMove+=(a,b)=>{
    if(!tracking||b.LeftButton!=System.Windows.Input.MouseButtonState.Pressed||Math.Abs(b.GetPosition(win).Y-start.Y)<12)return;
    tracking=false;DragDrop.DoDragDrop(card,new DataObject("FluxCard",n),DragDropEffects.Move);
   };
   card.AllowDrop=true;
   card.Drop+=(a,b)=>{
    string src=b.Data.GetData("FluxCard") as string;
    if(ui.Drag&&src!=n&&(src=="Services"||src=="Latency")){LayoutTiles(LayoutMask()^32);SaveLook();}
   };
  }
  studioReady=true;FillStudio();
  win.Closing+=(a,b)=>PersistStudio();
  InitDesktop();
 }
}
