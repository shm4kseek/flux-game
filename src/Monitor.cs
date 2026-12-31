using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Shapes;
using System.Windows.Threading;
partial class Bridge {
 class Batch {
  public DateTime At;
  public long[] Values;
  public int Sent;
 }
 static List<Batch> history=new List<Batch>();
 static string measuredHost="",health="",lastPing="—",lastNode="Ожидание";
 static bool physicalRoute;
 static List<long> received=new List<long>();
 static int sentCount;
 static void Record(string host,string node,int sent,long[] values,DateTime at){
  if(measuredHost!=host){history.Clear();measuredHost=host;}
  history.Add(new Batch{At=at,Sent=sent,Values=values});
  lastPing=values.Length==0?"—":((long)values.Average()).ToString();
  lastNode=node;
  DrawHistory();
 }
 static void DrawHistory(){
  var now=DateTime.UtcNow;
  history.RemoveAll(x=>(now-x.At).TotalSeconds>60);
  var data=history.SelectMany(x=>x.Values).ToArray();
  int sent=history.Sum(x=>x.Sent);
  double loss=sent>0?100.0*(sent-data.Length)/sent:0;
  double jitter=data.Length<2?0:data.Zip(data.Skip(1),(x,y)=>Math.Abs(x-y)).Average();
  Label("Loss",sent==0?"Потери  —":"Потери  "+loss.ToString("0.#")+" %");
  Label("Jitter","60 с   ·   Джиттер  "+(data.Length<2?"—":jitter.ToString("0.#")+" мс"));
  health=sent==0?"":data.Length==0?"Нет ответа":loss>0?"Есть потери":jitter>15?"Пинг меняется":data.Length>=6?"Сеть стабильна":"Есть связь";
  if(physicalRoute)Label("Summary",health==""?(Automatic&&CanRepeat?"Проверка сети":"Сеть подключена"):health);
  var plot=El<Canvas>("Plot");plot.Children.Clear();
  Visible("EmptyTrend",history.Count<2);
  if(history.Count>=2&&plot.ActualWidth>0&&ui.Chart&&!ui.Compact){
   var valid=history.Where(x=>x.Values.Length>0).Select(x=>x.Values.Average()).ToArray();
   double hi=valid.Length==0?1:valid.Max()+4,lo=valid.Length==0?0:Math.Max(0,valid.Min()-4);
   Point? prev=null;
   foreach(var batch in history){
    double x=4+(plot.ActualWidth-8)*(1-(now-batch.At).TotalSeconds/60);
    bool ok=batch.Values.Length>0;
    double y=ok?5+(plot.ActualHeight-10)*(hi-batch.Values.Average())/(hi-lo):plot.ActualHeight-5;
    var pt=new Point(x,y);
    if(ok&&prev.HasValue){
     var from=prev.Value;double mid=(from.X+x)/2;
     var curve=new PathFigure{StartPoint=from};
     curve.Segments.Add(new BezierSegment(new Point(mid,from.Y),new Point(mid,y),pt,true));
     var path=new Path{Data=new PathGeometry(new[]{curve}),Stroke=AccentInk(),StrokeThickness=2.2};
     plot.Children.Add(path);
    }
    var marker=new Ellipse{Width=6,Height=6,Fill=ok?AccentInk():Ink(amber)};
    Canvas.SetLeft(marker,x-3);Canvas.SetTop(marker,y-3);plot.Children.Add(marker);
    prev=ok?(Point?)pt:null;
   }
  }
  if(history.Count==0){lastPing="—";lastNode="Нет свежих данных";}
  if(widgetText!=null)widgetText.Text=lastPing+" мс   ·   "+lastNode+(ui.Stats&&sent>0?"   ·   "+loss.ToString("0.#")+" % потерь":"");
 }
 static void MonitorInit(){
  El<Canvas>("Plot").SizeChanged+=(a,b)=>DrawHistory();
#if !PREVIEW
  var clock=new DispatcherTimer{Interval=TimeSpan.FromSeconds(1)};
  clock.Tick+=(a,b)=>{if(history.Count>0)DrawHistory();};clock.Start();
  win.Closed+=(a,b)=>clock.Stop();
#endif
 }
#if PREVIEW
 static void DemoTrend(){
  history.Clear();
  int i=0;
  foreach(long n in new long[]{26,27,25,24,27,26,30,27,26,25,23,24})
   Record("1.1.1.1","Cloudflare",3,new[]{n-1,n,n+1},DateTime.UtcNow.AddSeconds(-55+5*i++));
  if(health!="Сеть стабильна"||history.Count!=12)throw new Exception("network history");
  Label("Summary",health);ui.TickRate=5;FillStudio();Label("Summary",health);
 }
#endif
}
