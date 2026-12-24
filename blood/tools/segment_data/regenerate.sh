#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
mkdir -p .blood/unicode
base=https://www.unicode.org/Public/17.0.0/ucd
for path in auxiliary/WordBreakProperty.txt auxiliary/GraphemeBreakProperty.txt emoji/emoji-data.txt DerivedCoreProperties.txt; do
    curl -fsSL "$base/$path" -o ".blood/unicode/${path##*/}"
done
mkdir -p .blood/unicode/search
for path in UnicodeData.txt PropList.txt DerivedCoreProperties.txt; do
    curl -fsSL "https://www.unicode.org/Public/18.0.0/ucd/$path" -o ".blood/unicode/search/$path"
done
(cd .blood/unicode && shasum -a 256 -c ../../tools/segment_data/SHA256SUMS)
blood run segment_data.main > .blood/unicode/segment_data.blood
mv .blood/unicode/segment_data.blood engine/text/segment_data.blood
