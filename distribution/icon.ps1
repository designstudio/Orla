# Render the Orla mark into a multi-resolution ICO. Only uses the Windows drawing libraries.
Add-Type -AssemblyName System.Drawing
$frames=foreach($size in 16,20,24,32,40,48,64,96,128,256){
 $bitmap=[Drawing.Bitmap]::new(1024,1024)
 $g=[Drawing.Graphics]::FromImage($bitmap)
 $g.SmoothingMode='AntiAlias'
 $g.ScaleTransform(4,4)
 function Fill-OrlaShape($x,$y,$w,$h,$radius,$color){
  $path=[Drawing.Drawing2D.GraphicsPath]::new()
  $d=2*$radius
  $path.AddArc($x,$y,$d,$d,180,90)
  $path.AddArc(($x+$w-$d),$y,$d,$d,270,90)
  $path.AddArc(($x+$w-$d),($y+$h-$d),$d,$d,0,90)
  $path.AddArc($x,($y+$h-$d),$d,$d,90,90)
  $path.CloseFigure()
  $brush=[Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml($color))
  $g.FillPath($brush,$path)
  $brush.Dispose();$path.Dispose()
 }
 Fill-OrlaShape 8 8 240 240 66 '#10263B'
 Fill-OrlaShape 44 59 168 138 69 '#65E4D0'
 Fill-OrlaShape 82 97 92 62 31 '#10263B'
 Fill-OrlaShape 140 121 85 44 22 '#10263B'
 Fill-OrlaShape 152 129 60 28 14 '#FFCB83'
 $stream=[IO.MemoryStream]::new()
 $small=[Drawing.Bitmap]::new($bitmap,$size,$size)
 $small.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
 if($size -eq 256){$small.Save("$PSScriptRoot\orla.png",[Drawing.Imaging.ImageFormat]::Png)}
 [pscustomobject]@{Size=$size;Bytes=$stream.ToArray()}
 $g.Dispose();$small.Dispose();$stream.Dispose();$bitmap.Dispose()
}
$writer=[IO.BinaryWriter]::new([IO.File]::Create("$PSScriptRoot\..\crates\shell\res\orla.ico"))
try{
 foreach($v in 0,1,$frames.Count){$writer.Write([uint16]$v)}
 $offset=6+16*$frames.Count
 foreach($f in $frames){
  $d=[byte]($f.Size%256)
  $writer.Write($d);$writer.Write($d);$writer.Write([uint16]0);$writer.Write([uint16]1);$writer.Write([uint16]32)
  $writer.Write([int]$f.Bytes.Length);$writer.Write([int]$offset);$offset+=$f.Bytes.Length
 }
 foreach($f in $frames){$writer.Write([byte[]]$f.Bytes)}
} finally {$writer.Dispose()}
