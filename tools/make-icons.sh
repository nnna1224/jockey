#!/usr/bin/env bash
# assets/icon/jockey.svg から、exe とトレイのアイコン（assets/icon/jockey.ico、jockey-paused.ico）を作り直す。
#
#   nix develop -c tools/make-icons.sh [PNG を残すフォルダ]
#
# 作った .ico はリポジトリに入れてあるので、ビルドにこのスクリプトと変換ツールは要らない。
# 図柄の SVG を差し替えたときだけ実行する。PNG を残すフォルダを渡すと、各サイズの PNG をそこに置く（見え方の確認用）。
#
# - 図柄を外接矩形で正方形に切り抜き（余白は少しだけ）、小さいサイズでも大きく見えるようにする。
# - 一時停止中の版は、グレースケールにして明るさを落とし、右下に一時停止のマーク（濃い円に白い ‖）を重ねる（APP-R-8）。
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
icon_dir=$root/assets/icon
sizes=(16 20 24 32 40 48 64 256)
master_size=1024

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
out=${1:-$work}
mkdir -p "$out"

# 外接矩形で切り抜き、余白 3% を付けた正方形の原寸
rsvg-convert -w 2048 -h 2048 "$icon_dir/jockey.svg" -o "$work/full.png"
magick "$work/full.png" -trim +repage -background none -gravity center \
  -resize "$((master_size * 94 / 100))x$((master_size * 94 / 100))" \
  -extent "${master_size}x${master_size}" "$work/master.png"

# 一時停止のマーク：右下の円（白い縁を含めて端に収まる大きさ）に白い縦棒 2 本
c=$((master_size * 72 / 100)) r=$((master_size * 28 / 100 - 16))
bar_w=$((master_size * 9 / 100)) bar_h=$((master_size * 28 / 100)) gap=$((master_size * 7 / 100))
top=$((c - bar_h / 2)) bottom=$((c + bar_h / 2))
left1=$((c - gap / 2 - bar_w)) left2=$((c + gap / 2))
magick "$work/master.png" -colorspace Gray -modulate 80 -colorspace sRGB \
  -fill '#2b2b2b' -stroke white -strokewidth 24 -draw "circle $c,$c $c,$((c + r))" \
  -fill white -stroke none \
  -draw "rectangle $left1,$top $((left1 + bar_w)),$bottom" \
  -draw "rectangle $left2,$top $((left2 + bar_w)),$bottom" \
  "$work/master-paused.png"

for name in jockey jockey-paused; do
  master=$work/master${name#jockey}.png
  for size in "${sizes[@]}"; do
    magick "$master" -filter Lanczos -resize "${size}x${size}" "PNG32:$out/$name-$size.png"
  done
  # 256 px は PNG のまま入れて小さくする（ImageMagick の ico は全サイズをビットマップで入れる）
  icotool -c -o "$icon_dir/$name.ico" "$out/$name-"{16,20,24,32,40,48,64}.png --raw="$out/$name-256.png"
done
