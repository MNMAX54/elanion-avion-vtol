# Assemble plans + calque + son : bash monter.sh sortie.mp4 [version légère.mp4]
. /private/tmp/claude-501/s/778754693467/scratchpad/work/env.sh
set -e; D=$S/video/plans; T=$S/video/tmp; mkdir -p $T; cd $S/video
HD="scale=1920:1080:flags=lanczos:in_color_matrix=bt601:in_range=pc:out_color_matrix=bt709:out_range=tv,unsharp=5:5:0.35:5:5:0,setsar=1,format=yuv420p"
TAG="-colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv"
seg(){ ffmpeg -v error -y -framerate 24 -i $D/${1}_%04d.jpg -vf "$HD" -frames:v $2 $TAG -c:v libx264 -crf 12 -preset veryfast $T/$1.mp4; }
lent(){ # plan rendu une image sur deux : images intermédiaires calculées par estimation de mouvement
  ffmpeg -v error -y -framerate 12 -pattern_type glob -i "$D/${1}_*.jpg" -vf "minterpolate=fps=24:mi_mode=mci:mc_mode=aobmc:me_mode=bidir:vsbmc=1:scd=none,$HD,tpad=stop_mode=clone:stop=6,setpts=N/24/TB" -frames:v $2 $TAG -c:v libx264 -crf 12 -preset veryfast $T/$1.mp4; }
noir(){ ffmpeg -v error -y -f lavfi -i color=0x0b1219:s=1920x1080:r=24 -vf "scale=out_color_matrix=bt709:out_range=tv,setsar=1,format=yuv420p" -frames:v $2 $TAG -c:v libx264 -crf 12 -preset veryfast $T/$1.mp4; }
if [ -z "$FINAL" ]; then   # FINAL=1 : ne refait que l'encodage final
lent aube 96 & lent aile 96 & lent final 108 & wait
seg volets 96 & seg envol 96 & seg pieds 72 & wait; seg rayonx 120 & seg cassette 96 & seg bascule 108 & wait; seg bord 60 & seg tonneau 84 & seg looping 84 & wait; seg pose_ 108 & seg impression 96 & seg montage 120 & wait
noir carte 192; noir cerveau 108; noir carton 84; : > $T/liste.txt
for n in aube aile volets envol pieds rayonx cassette bascule bord tonneau looping carte pose_ impression montage cerveau final carton; do echo "file '$T/$n.mp4'" >> $T/liste.txt; done
ffmpeg -v error -y -f concat -safe 0 -i $T/liste.txt -c copy $T/fond.mp4
fi
F="[0]setpts=N/24/TB[a];[1]scale=out_color_matrix=bt709:out_range=tv,format=yuva420p,setpts=N/24/TB[b];[a][b]overlay,fade=t=in:st=0:d=0.5,fade=t=out:st=75.2:d=0.8,format=yuv420p"
enc(){ ffmpeg -v error -y -reinit_filter 0 -i $T/fond.mp4 -framerate 24 -i $S/video/calque/%04d.png -i $S/video/son.wav -filter_complex "$F[v]" -map "[v]" -map 2:a -r 24 $TAG -c:v libx264 -crf $2 -preset medium -profile:v high -c:a aac -b:a 256k -movflags +faststart -t 76 "$1"; ffprobe -v error -show_entries stream=codec_type,width,height,nb_frames,duration -of csv=p=0 "$1"; ls -la "$1" | awk '{print $5}'; }
enc "$1" 18; [ -n "$2" ] && enc "$2" 23
