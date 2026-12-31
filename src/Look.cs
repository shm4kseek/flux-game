using System;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Collections.Generic;
using System.Linq;
partial class Bridge {
 static bool moving=true,loadingLook;
 static int palette;
 static readonly List<ImageBrush> textures=new List<ImageBrush>();
 static readonly List<Border> frosts=new List<Border>(),lights=new List<Border>();
 static readonly string[] hues={"#65C5FF","#B095FF","#4EDDC7","#FF96B4","#111113","#929CA8","#EBF7FF","#182F62"};
 static readonly string[] titles={"Океан","Ирис","Мята","Роза","Обсидиан","Титан","Иней","Полночь"};
 static readonly BitmapSource[,] cache=new BitmapSource[8,1];
 static readonly string lookPath=Path.Combine(gameDir,"glass.ini");
 static BitmapSource Tint(BitmapSource original,int id){
  var src=new FormatConvertedBitmap(original,PixelFormats.Bgra32,null,0);
  int stride=src.PixelWidth*4;
  byte[] pixels=new byte[stride*src.PixelHeight];src.CopyPixels(pixels,stride,0);
  for(int i=0;i<pixels.Length;i+=4){
   int b=pixels[i],g=pixels[i+1],r=pixels[i+2];
   if(id==4){
    int l=(b+g*2+r)/4;
    byte v=(byte)(l*l*185/65025);
    pixels[i]=pixels[i+1]=pixels[i+2]=v;
   }
   if(id>=5){
    double t=(r+g+b)/765.0;
    if(id==5){pixels[i]=(byte)(42+t*169);pixels[i+1]=(byte)(38+t*165);pixels[i+2]=(byte)(33+t*164);}
    if(id==6){pixels[i]=(byte)(125+130*t);pixels[i+1]=(byte)(103+147*t);pixels[i+2]=(byte)(87+156*t);}
    if(id==7){pixels[i]=(byte)(40+118*t);pixels[i+1]=(byte)(12+72*t);pixels[i+2]=(byte)(6+40*t);}
   }
   if(id==1){pixels[i+2]=(byte)((b*47+r*53)/100);pixels[i+1]=(byte)((g*4+r)/5);}
   if(id==2){pixels[i]=(byte)((b*63+g*37)/100);pixels[i+1]=(byte)((b*74+g*26)/100);}
   if(id==3){pixels[i+2]=(byte)((b*77+r*23)/100);pixels[i+1]=(byte)((r+g)/2);pixels[i]=(byte)((b*62+g*38)/100);}
  }
  var result=BitmapSource.Create(src.PixelWidth,src.PixelHeight,96,96,PixelFormats.Bgra32,null,pixels,stride);result.Freeze();return result;
 }
 static void Colorize(int id){
  palette=id;win.Resources["TopTint"]=id==4?Color.FromArgb(176,0,0,0):Color.FromArgb(176,4,18,39);
  var keys=win.Resources.Keys.Cast<object>().OfType<string>().Where(k=>k.StartsWith("Hue")).ToArray();
  foreach(string key in keys){
   Color col=(Color)ColorConverter.ConvertFromString("#"+key.Substring(3));
   if(id==4){
    int n=(col.R+col.G*2+col.B)/4;
    byte v=(byte)(n<90?n/2:n);
    col=Color.FromArgb(col.A,v,v,v);
   }
   win.Resources[key]=new SolidColorBrush(col);
  }
  foreach(var light in lights){
   var stops=((RadialGradientBrush)light.Background).GradientStops;
   stops[0].Color=id==4?Color.FromArgb(48,255,255,255):Color.FromArgb(68,199,237,255);
   stops[1].Color=id==4?Color.FromArgb(0,255,255,255):Color.FromArgb(0,200,230,255);
  }
  ShowMode(watch.mode);
  for(int k=0;k<1;k++){
   if(cache[id,k]==null)cache[id,k]=Tint(cache[0,k],id);
   El<Image>("Tide").Source=cache[id,k];
  }
  foreach(var t in textures)t.ImageSource=cache[id,0];
  var children=El<System.Windows.Controls.Primitives.UniformGrid>("Swatches").Children;
  for(int n=0;n<titles.Length;n++){
   Button b=(Button)children[n];b.Background=Ink(n==id?"#40FFFFFF":"#0CFFFFFF");
   b.BorderBrush=Ink(n==id?(id==4?"#FFFFFF":hues[n]):"#33FFFFFF");
   b.FontWeight=n==id?FontWeights.Bold:FontWeights.Normal;
  }
  ApplyLook();if(studioReady)TouchStudio();
 }
 static void Shape(){
  var root=El<Grid>("Surface");double r=El<Slider>("Radius").Value;
  double w=root.ActualWidth,h=root.ActualHeight;
  if(w<=2||h<=2)return;
  // A soft inner edge over the white silhouette avoids a hard clip through the stroke.
  var inner=new RectangleGeometry(new Rect(1,1,w-2,h-2),r-1,r-1);
  root.OpacityMask=new DrawingBrush(new GeometryDrawing(Brushes.White,null,inner)){
   ViewboxUnits=BrushMappingMode.Absolute,Viewbox=new Rect(0,0,w,h),Stretch=Stretch.Fill
  };
  El<Border>("Outline").CornerRadius=new CornerRadius(r);
 }
 static void Visible(string id,bool show){
  El<FrameworkElement>(id).Visibility=show?Visibility.Visible:Visibility.Collapsed;
 }
 static int LayoutMask(){
  int mask=0;
  for(int i=0;i<6;i++)if(El<CheckBox>("Tile"+i).IsChecked==true)mask|=1<<i;
  return mask;
 }
 static void LayoutTiles(int mask){
  for(int i=0;i<6;i++)El<CheckBox>("Tile"+i).IsChecked=(mask&(1<<i))!=0;
  Visible("ZapRow",(mask&1)!=0);Visible("AppsRow",(mask&2)!=0);
  Visible("Services",(mask&11)!=0);Visible("SeparatorLine",(mask&3)==3);
  Visible("Latency",(mask&4)!=0);Visible("ChatRow",(mask&8)!=0);Visible("ChatSeparator",(mask&8)!=0&&(mask&3)!=0);
  Visible("Advice",(mask&16)!=0);Visible("Game",(mask&1)!=0);
  var list=El<StackPanel>("Dashboard").Children;
  var ping=El<Border>("Latency");var services=El<Border>("Services");
  bool first=(mask&32)!=0;
  if((list.IndexOf(ping)<list.IndexOf(services))!=first){
   list.Remove(ping);list.Insert(list.IndexOf(services)+(first?0:1),ping);
  }
  if(studioReady&&ui.Compact){Visible("Services",false);Visible("Advice",false);}
  ping.Margin=first?new Thickness(0,0,0,14):new Thickness(0,14,0,0);
 }
 static void ApplyLook(){
  var radius=El<Slider>("Radius").Value;var frost=El<Slider>("Frost").Value;
  moving=El<CheckBox>("Motion").IsChecked==true;
  foreach(var l in lights)l.Opacity=moving?1:0;
  double blur=El<Slider>("Blur").Value,light=El<Slider>("Light").Value;
  El<Image>("Tide").Opacity=light/100;
  win.Topmost=El<CheckBox>("Pinned").IsChecked==true;
  foreach(var panel in frosts)((System.Windows.Media.Effects.BlurEffect)panel.Effect).Radius=blur;
  Label("BlurText",blur+" px"); Label("LightText",light+" %");
  Shape();Label("RadiusText",radius+" px");Label("FrostText",frost+" %");
  var bg=Ink(new[]{"#071733","#1E1034","#05232B","#310F25","#030304","#13171F","#293B50","#070D21"}[palette]);bg.Opacity=.96-.007*frost;
  foreach(var frame in new[]{"Services","Latency"})El<Border>(frame).Background=bg;
  foreach(var f in frosts)f.Opacity=palette==4?.12+.004*frost:.12+.006*frost;
 }
 static void SetLook(int id,int radius,int frost,bool motion,int blur=14,int light=100,bool pinned=false){
  loadingLook=true;El<Slider>("Radius").Value=radius;El<Slider>("Frost").Value=frost;
  El<Slider>("Blur").Value=blur;El<Slider>("Light").Value=light;El<CheckBox>("Pinned").IsChecked=pinned;
  El<CheckBox>("Motion").IsChecked=motion;Colorize(id);loadingLook=false;
 }
 static void SaveLook(){
#if !PREVIEW
  PersistStudio();
  try{Directory.CreateDirectory(gameDir);File.WriteAllText(lookPath,String.Join(",",palette,(int)El<Slider>("Radius").Value,(int)El<Slider>("Frost").Value,moving?1:0,(int)El<Slider>("Blur").Value,(int)El<Slider>("Light").Value,win.Topmost?1:0,LayoutMask(),El<CheckBox>("WideType").IsChecked==true?1:0));}
  catch(Exception e){Error(e);}
#endif
 }
 static void Appearance(bool show){
  if(show){Panel(false);GameList(false);Help(false);}
  else if(El<Border>("Settings").Visibility==Visibility.Visible)SaveLook();
  El<Border>("Settings").Visibility=show?Visibility.Visible:Visibility.Collapsed;
  El<ScrollViewer>("Body").IsHitTestVisible=!show;System.Windows.Input.KeyboardNavigation.SetTabNavigation(El<ScrollViewer>("Body"),show?System.Windows.Input.KeyboardNavigationMode.None:System.Windows.Input.KeyboardNavigationMode.Continue);
  if(show)Btn("DoneLook").Focus();
 }
 static void Typography(bool wide){
  El<CheckBox>("WideType").IsChecked=wide;
  win.Resources["DisplayFont"]=wide?new FontFamily(new Uri("pack://application:,,,/"),"./fonts/#Russo One, Segoe UI"):win.FontFamily;
  win.Resources["DisplayWeight"]=wide?FontWeights.Normal:FontWeights.Bold;
  win.Resources["DisplayWidth"]=new ScaleTransform(wide?1.19:1,1);
 }
 static void SetupLook(){
  Typography(true);
  El<CheckBox>("WideType").Click+=(o,e)=>Typography(El<CheckBox>("WideType").IsChecked==true);
  cache[0,0]=(BitmapSource)El<Image>("Tide").Source;
  for(int i=0;i<titles.Length;i++){
   int n=i;var stack=new StackPanel();
   stack.Children.Add(new System.Windows.Shapes.Ellipse{Width=22,Height=22,Margin=new Thickness(0,0,0,5),Fill=new LinearGradientBrush(Colors.White,(Color)ColorConverter.ConvertFromString(hues[n]),68)});
   stack.Children.Add(new TextBlock{Text=titles[n],HorizontalAlignment=HorizontalAlignment.Center});
   var b=new Button{Content=stack,FontSize=13,Margin=new Thickness(2),Padding=new Thickness(2,8,2,8)};
   System.Windows.Automation.AutomationProperties.SetName(b,titles[n]);b.Click+=(o,e)=>Colorize(n);
   El<System.Windows.Controls.Primitives.UniformGrid>("Swatches").Children.Add(b);
  }
  try{
   int[] a=File.ReadAllText(lookPath).Split(',').Select(Int32.Parse).ToArray();
   if((a.Length<7||a.Length>9)||a[0]<0||a[0]>=titles.Length)throw new FormatException();
   Typography(a.Length<9||a[8]==1);LayoutTiles(a.Length>=8?a[7]:31);SetLook(a[0],a[1],a[2],a[3]==1,a[4],a[5],a[6]==1);
  }catch{LayoutTiles(31);SetLook(4,34,60,true);}
  El<Grid>("Surface").SizeChanged+=(o,e)=>Shape();
  foreach(string n in new[]{"Radius","Frost","Blur","Light"})El<Slider>(n).ValueChanged+=(o,e)=>{if(!loadingLook)ApplyLook();};
  El<CheckBox>("Pinned").Click+=(o,e)=>ApplyLook();
  El<CheckBox>("Motion").Click+=(o,e)=>ApplyLook();
  Btn("Look").Click+=(o,e)=>{Preferences(false);Appearance(!El<Border>("Settings").IsVisible);};
  Btn("DoneLook").Click+=(o,e)=>Appearance(false);
  for(int i=0;i<6;i++)El<CheckBox>("Tile"+i).Click+=(o,e)=>LayoutTiles(LayoutMask());
  Btn("ResetLook").Click+=(o,e)=>{paper=null;ui.Wallpaper="";ApplyPack(new StylePack{TickRate=ui.TickRate,Chart=ui.Chart,Stats=ui.Stats,WidgetOpacity=ui.WidgetOpacity,WidgetSize=ui.WidgetSize});};
  win.Closing+=(o,e)=>{if(El<Border>("Settings").IsVisible)SaveLook();};
  El<StackPanel>("Grip").MouseLeftButtonDown+=(o,e)=>{if(e.ClickCount==1&&e.LeftButton==System.Windows.Input.MouseButtonState.Pressed)win.DragMove();};
 }
}
