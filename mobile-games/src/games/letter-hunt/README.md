# Letter Hunt · Săn Chữ

<img src="../../../posters/en/letter-hunt.webp" width="270" alt="Letter Hunt on a phone screen">

Find eight hidden words on each board by sliding across them, or tap the first and the last letter. Fourteen themes in each language.

Tìm tám từ ẩn trên mỗi bảng bằng cách trượt qua, hoặc chạm chữ đầu rồi chữ cuối. Mỗi ngôn ngữ có mười bốn chủ đề.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=letter-hunt` (add `&lang=vi` for Vietnamese).

## How to play

- Slide across the letters of a hidden word.
- Or tap its first letter, then its last.

## How it is built

Long words are placed first and crossings are preferred, then the gaps are filled with the theme's own letters so that nothing stands out. The board is searched again afterwards: each word must be there exactly once, and no rude word may have appeared by chance. Vietnamese letters keep their accents.

## What the tests show

- Every word was found on 56 boards, from either end, and lay on the board exactly once.

## In a full version

Your own word lists, more languages, words that are read aloud when found, and printable sheets.

## Similar open-source projects

- [joshbduncan/word-search-generator](https://github.com/joshbduncan/word-search-generator)
- [bunkat/wordfind](https://github.com/bunkat/wordfind)

No code or art was copied from them.
