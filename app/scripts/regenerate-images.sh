#!/usr/bin/env bash
# Regenerate responsive derivatives from the in-repo masters.
# Masters: products/{slug}.jpg (1184w) in storage (seeder source:
# frontend/assets/images/img-NN.jpg), home/hero.jpg (1392w),
# home/cat-*.jpg (704x880 portrait crops). Requires ffmpeg.
set -euo pipefail
cd "$(dirname "$0")/.."
PUB=storage/app/public

for jpg in "$PUB"/products/*.jpg; do
  case "$jpg" in *-640.jpg|*-portrait.jpg) continue;; esac
  stem="${jpg%.jpg}"
  ffmpeg -y -hide_banner -loglevel error -i "$jpg" -vf "scale=640:-2:flags=lanczos" -q:v 3 "${stem}-640.jpg"
  ffmpeg -y -hide_banner -loglevel error -i "$jpg" -c:v libwebp -quality 80 -compression_level 6 "${stem}.webp"
  ffmpeg -y -hide_banner -loglevel error -i "$jpg" -vf "crop=ih*4/5:ih:(iw-ih*4/5)/2:0,scale=640:-2:flags=lanczos" -q:v 3 "${stem}-portrait.jpg"
  ffmpeg -y -hide_banner -loglevel error -i "$jpg" -vf "crop=ih*4/5:ih:(iw-ih*4/5)/2:0,scale=640:-2:flags=lanczos" -c:v libwebp -quality 80 -compression_level 6 "${stem}-portrait.webp"
done

ffmpeg -y -hide_banner -loglevel error -i "$PUB/home/hero.jpg" -vf "scale=768:-2:flags=lanczos" -q:v 3 "$PUB/home/hero-768.jpg"
ffmpeg -y -hide_banner -loglevel error -i "$PUB/home/hero.jpg" -c:v libwebp -quality 80 -compression_level 6 "$PUB/home/hero.webp"
ffmpeg -y -hide_banner -loglevel error -i "$PUB/home/hero.jpg" -vf "scale=768:-2:flags=lanczos" -c:v libwebp -quality 80 -compression_level 6 "$PUB/home/hero-768.webp"

for jpg in "$PUB"/home/cat-*.jpg; do
  case "$jpg" in *-480.jpg) continue;; esac
  stem="${jpg%.jpg}"
  ffmpeg -y -hide_banner -loglevel error -i "$jpg" -vf "scale=480:-2:flags=lanczos" -q:v 3 "${stem}-480.jpg"
  ffmpeg -y -hide_banner -loglevel error -i "$jpg" -c:v libwebp -quality 80 -compression_level 6 "${stem}.webp"
  ffmpeg -y -hide_banner -loglevel error -i "$jpg" -vf "scale=480:-2:flags=lanczos" -c:v libwebp -quality 80 -compression_level 6 "${stem}-480.webp"
done
echo "derivatives regenerated"
