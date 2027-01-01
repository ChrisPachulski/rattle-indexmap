# How fast the map is

Measured on January 1 2027 at 7:05 AM PST, on an Intel Core i9-10910 in a Linux container (Docker on a Mac). No other build or test that uses
the lanes' lock ran in the container. Its load average was still coming down from 5 to 3, so small differences mean nothing; the raw
numbers show the spread.

- **indexmap** is indexmap 2.15.0, by `cargo build --release` (rustc 1.96.1).
- **ours, rustc** and **ours, Rattle** are this library, by the same and by Rattle's O3 (commit `3237c1496`). The Rattle program is built
  with `proved = False`, as its rule says, from the sources that `bazel build` proves.
- **the port** is `indexmap` of https://github.com/jiayaoqijia/indexmap-rattle, commit `080bc43` (GPL), built by Rattle the same way. It was
  only run, and its source not read. Its maps have the type `IndexMap<K, V, FoldState>`: a fast hash with a fixed start. The others use SipHash
  with random keys, which an attacker can't make collide, and which takes longer.
- **before** is this library up to now, with rustc: a table with linear probing that had no contracts.

Times are microseconds for a whole round, the median of 7 runs, each itself the median of 15 rounds. Lower is better. A round is 200,000
operations on up to 200,000 entries, with text keys such as `title:123456` or with `u64` keys, but

- `count` is 200,000 `entry(..).or_insert(0)` on 1,000 keys;
- `recent-500` is 20,000 times `shift_remove` and `insert`, and `shift_remove_index(0)` when there are more than 500;
- `shift-remove` is 20 of them from the map of all 200,000 words, without the repeated ones;
- names that end in `-1000` are 1,000 operations on up to 1,000 entries.

| What | indexmap, rustc | ours, rustc | ours, Rattle | the port, Rattle | before, rustc |
|---|---|---|---|---|---|
| insert | 24775 | 29897 | 17642 | 11624 | 26839 |
| insert-u64 | 14933 | 16453 | 9149 | 4601 | 13077 |
| get | 23923 | 21684 | 23219 | 7669 | 22040 |
| get-missing | 10941 | 15282 | 8793 | 6488 | 9090 |
| get-u64 | 8125 | 6962 | 14599 | 2904 | 8678 |
| count | 3602 | 3600 | 4006 | 1383 | 4323 |
| recent-500 | 27869 | 13899 | 20659 | 21836 | 10535 |
| shift-remove | 16612 | 16484 | 19603 | 48012 | 10013 |
| swap-remove | 18545 | 15261 | 11415 | 9847 | 23538 |
| iterate | 185 | 147 | 266 | 218 | 276 |
| insert-1000 | 40.6 | 43.4 | 34.0 | 29.3 | 48.6 |
| get-1000 | 28.9 | 21.6 | 18.2 | 7.7 | 21.6 |
| get-missing-1000 | 23.6 | 16.9 | 13.8 | 9.4 | 18.6 |
| get-u64-1000 | 15.9 | 16.0 | 19.2 | 2.5 | 16.1 |
| swap-remove-1000 | 43.9 | 32.4 | 24.7 | 20.7 | 38.2 |

Where this library loses:

- The port, with its faster hash, takes less time than ours with Rattle in all but `recent-500` and `shift-remove`: 20% less for `iterate`, a
  third of the time for `get`, and a fifth or less for `get-u64`.
- With Rattle, `get-u64` takes 80% longer than indexmap's with rustc, `iterate` 44%, `get-u64-1000` 21%, `shift-remove` 18% and `count` 11%.
- With rustc, `get-missing` takes 40% longer than indexmap's, `insert` 21% and `insert-u64` 10%.
- The table that is proved costs something against the one before: with rustc, `get-missing` takes 68% longer, `shift-remove` 65%,
  `recent-500` 32%, `insert-u64` 26% and `insert` 11%. `swap-remove` takes 35% less, `iterate` 47%, and the rest is about the same or less.

```sh
RATTLE=/path/to/rattle/rattle OUT=/some/folder ./run.sh build
OUT=/some/folder ./run.sh measure
```

The last two columns need `EXTRA="old-rustc port-rattle"` and their own programs in `OUT`, as `indexmap-old-rustc` and `indexmap-port-rattle`.

## Raw numbers

Run, what, program, median and least nanoseconds of a round, and a sum of the results, which is the same for all five programs.

```text
1 insert original-rustc 24775369 18963673 9c4a611af87b7c40
1 insert ours-rustc 24374029 18470096 9c4a611af87b7c40
1 insert ours-rattle 12195905 9916608 9c4a611af87b7c40
1 insert old-rustc 21296798 17347595 9c4a611af87b7c40
1 insert port-rattle 9478068 8177721 9c4a611af87b7c40
1 insert-u64 original-rustc 13799092 10908596 1da5f2bd150203b0
1 insert-u64 ours-rustc 13337602 11707185 1da5f2bd150203b0
1 insert-u64 ours-rattle 8625901 6237675 1da5f2bd150203b0
1 insert-u64 old-rustc 11520028 10412746 1da5f2bd150203b0
1 insert-u64 port-rattle 4145601 4086723 1da5f2bd150203b0
1 get original-rustc 14206267 11615888 6ba1470bdbcea2b0
1 get ours-rustc 18211327 11780279 6ba1470bdbcea2b0
1 get ours-rattle 12719704 8171361 6ba1470bdbcea2b0
1 get old-rustc 11119547 9258089 6ba1470bdbcea2b0
1 get port-rattle 4864371 4285440 6ba1470bdbcea2b0
1 get-missing original-rustc 7173876 6963046 0000000000010e70
1 get-missing ours-rustc 8903581 6848028 0000000000010e70
1 get-missing ours-rattle 5758300 5567322 0000000000010e70
1 get-missing old-rustc 7595311 7107968 0000000000010e70
1 get-missing port-rattle 6124774 5702070 0000000000010e70
1 get-u64 original-rustc 5406409 5087671 890415b1b69176e0
1 get-u64 ours-rustc 6833857 5537742 890415b1b69176e0
1 get-u64 ours-rattle 7574346 5664666 890415b1b69176e0
1 get-u64 old-rustc 5264335 5164991 890415b1b69176e0
1 get-u64 port-rattle 1974240 1817116 890415b1b69176e0
1 count original-rustc 3005899 2904920 3762dafa57ea5520
1 count ours-rustc 2948453 2876200 3762dafa57ea5520
1 count ours-rattle 3603999 3533342 3762dafa57ea5520
1 count old-rustc 3800477 3486578 3762dafa57ea5520
1 count port-rattle 1190869 1148038 3762dafa57ea5520
1 recent-500 original-rustc 25239718 23681435 7be9a29bdf862fb0
1 recent-500 ours-rustc 12514868 11806954 7be9a29bdf862fb0
1 recent-500 ours-rattle 17505888 17265216 7be9a29bdf862fb0
1 recent-500 old-rustc 8933444 8539064 7be9a29bdf862fb0
1 recent-500 port-rattle 16203237 14751442 7be9a29bdf862fb0
1 shift-remove original-rustc 10609286 8989111 bbb12c75fb901a70
1 shift-remove ours-rustc 16484064 9088075 bbb12c75fb901a70
1 shift-remove ours-rattle 12231161 9240151 bbb12c75fb901a70
1 shift-remove old-rustc 9821469 5835743 bbb12c75fb901a70
1 shift-remove port-rattle 35087529 31091545 bbb12c75fb901a70
1 swap-remove original-rustc 18544660 12566194 a673f9d8ca8f0470
1 swap-remove ours-rustc 20637051 10377352 a673f9d8ca8f0470
1 swap-remove ours-rattle 9298977 8305846 a673f9d8ca8f0470
1 swap-remove old-rustc 15760923 13103564 a673f9d8ca8f0470
1 swap-remove port-rattle 8262119 7588644 a673f9d8ca8f0470
1 iterate original-rustc 146147 139041 301566d7b8ebefb0
1 iterate ours-rustc 147547 103041 301566d7b8ebefb0
1 iterate ours-rattle 266231 218898 301566d7b8ebefb0
1 iterate old-rustc 116674 115008 301566d7b8ebefb0
1 iterate port-rattle 139230 113642 301566d7b8ebefb0
1 insert-1000 original-rustc 34633 33819 d603c276439cac40
1 insert-1000 ours-rustc 36558 35282 d603c276439cac40
1 insert-1000 ours-rattle 29884 29420 d603c276439cac40
1 insert-1000 old-rustc 40348 39255 d603c276439cac40
1 insert-1000 port-rattle 25270 23790 d603c276439cac40
1 get-1000 original-rustc 42876 26081 8e1777f759598890
1 get-1000 ours-rustc 19852 19720 8e1777f759598890
1 get-1000 ours-rattle 16296 15868 8e1777f759598890
1 get-1000 old-rustc 19216 19150 8e1777f759598890
1 get-1000 port-rattle 6899 6836 8e1777f759598890
1 get-missing-1000 original-rustc 20805 20687 74a5294a5294a520
1 get-missing-1000 ours-rustc 15800 15674 74a5294a5294a520
1 get-missing-1000 ours-rattle 12691 12569 74a5294a5294a520
1 get-missing-1000 old-rustc 19300 16097 74a5294a5294a520
1 get-missing-1000 port-rattle 8427 7898 74a5294a5294a520
1 get-u64-1000 original-rustc 14237 14136 13d82a92ab93bb90
1 get-u64-1000 ours-rustc 14279 14233 13d82a92ab93bb90
1 get-u64-1000 ours-rattle 16910 16852 13d82a92ab93bb90
1 get-u64-1000 old-rustc 14602 14517 13d82a92ab93bb90
1 get-u64-1000 port-rattle 2142 2080 13d82a92ab93bb90
1 swap-remove-1000 original-rustc 39135 37160 f43f61ed2a5ac540
1 swap-remove-1000 ours-rustc 28300 26386 f43f61ed2a5ac540
1 swap-remove-1000 ours-rattle 21230 20471 f43f61ed2a5ac540
1 swap-remove-1000 old-rustc 33485 32230 f43f61ed2a5ac540
1 swap-remove-1000 port-rattle 18508 17837 f43f61ed2a5ac540
2 insert original-rustc 21739009 17529080 9c4a611af87b7c40
2 insert ours-rustc 31253656 22141075 9c4a611af87b7c40
2 insert ours-rattle 21391970 10718696 9c4a611af87b7c40
2 insert old-rustc 23589043 17970818 9c4a611af87b7c40
2 insert port-rattle 11624469 8123749 9c4a611af87b7c40
2 insert-u64 original-rustc 14324485 11576886 1da5f2bd150203b0
2 insert-u64 ours-rustc 14498375 11187774 1da5f2bd150203b0
2 insert-u64 ours-rattle 8247619 6910665 1da5f2bd150203b0
2 insert-u64 old-rustc 14658952 10843546 1da5f2bd150203b0
2 insert-u64 port-rattle 4090487 3918431 1da5f2bd150203b0
2 get original-rustc 23923012 13306907 6ba1470bdbcea2b0
2 get ours-rustc 18833054 14769353 6ba1470bdbcea2b0
2 get ours-rattle 13791842 8793217 6ba1470bdbcea2b0
2 get old-rustc 13669362 10033284 6ba1470bdbcea2b0
2 get port-rattle 7669186 4426891 6ba1470bdbcea2b0
2 get-missing original-rustc 8992311 8125804 0000000000010e70
2 get-missing ours-rustc 7620015 7184718 0000000000010e70
2 get-missing ours-rattle 7033078 5769086 0000000000010e70
2 get-missing old-rustc 7588257 7381744 0000000000010e70
2 get-missing port-rattle 5773402 5185869 0000000000010e70
2 get-u64 original-rustc 7952309 5512139 890415b1b69176e0
2 get-u64 ours-rustc 6957914 5781607 890415b1b69176e0
2 get-u64 ours-rattle 14599033 7186133 890415b1b69176e0
2 get-u64 old-rustc 7475437 5609547 890415b1b69176e0
2 get-u64 port-rattle 2412773 2125822 890415b1b69176e0
2 count original-rustc 5784837 3360227 3762dafa57ea5520
2 count ours-rustc 4767337 3414663 3762dafa57ea5520
2 count ours-rattle 7249328 6371758 3762dafa57ea5520
2 count old-rustc 5278183 4000231 3762dafa57ea5520
2 count port-rattle 1383072 1341085 3762dafa57ea5520
2 recent-500 original-rustc 27415204 26271862 7be9a29bdf862fb0
2 recent-500 ours-rustc 13471809 13061333 7be9a29bdf862fb0
2 recent-500 ours-rattle 20658674 18431394 7be9a29bdf862fb0
2 recent-500 old-rustc 17468387 12025920 7be9a29bdf862fb0
2 recent-500 port-rattle 28904483 18892290 7be9a29bdf862fb0
2 shift-remove original-rustc 24424278 12773692 bbb12c75fb901a70
2 shift-remove ours-rustc 19771929 10905934 bbb12c75fb901a70
2 shift-remove ours-rattle 22866173 12664727 bbb12c75fb901a70
2 shift-remove old-rustc 17946258 7706689 bbb12c75fb901a70
2 shift-remove port-rattle 63933050 47389541 bbb12c75fb901a70
2 swap-remove original-rustc 28414804 15871463 a673f9d8ca8f0470
2 swap-remove ours-rustc 26269048 13118805 a673f9d8ca8f0470
2 swap-remove ours-rattle 10616615 9422988 a673f9d8ca8f0470
2 swap-remove old-rustc 26929896 18510534 a673f9d8ca8f0470
2 swap-remove port-rattle 11571329 9423823 a673f9d8ca8f0470
2 iterate original-rustc 275836 187726 301566d7b8ebefb0
2 iterate ours-rustc 227237 165960 301566d7b8ebefb0
2 iterate ours-rattle 346461 188806 301566d7b8ebefb0
2 iterate old-rustc 223463 170554 301566d7b8ebefb0
2 iterate port-rattle 264465 198456 301566d7b8ebefb0
2 insert-1000 original-rustc 40590 39834 d603c276439cac40
2 insert-1000 ours-rustc 43187 42836 d603c276439cac40
2 insert-1000 ours-rattle 34184 33359 d603c276439cac40
2 insert-1000 old-rustc 49101 47519 d603c276439cac40
2 insert-1000 port-rattle 30917 28417 d603c276439cac40
2 get-1000 original-rustc 28602 28436 8e1777f759598890
2 get-1000 ours-rustc 21461 21344 8e1777f759598890
2 get-1000 ours-rattle 18336 18251 8e1777f759598890
2 get-1000 old-rustc 21583 21389 8e1777f759598890
2 get-1000 port-rattle 7670 7612 8e1777f759598890
2 get-missing-1000 original-rustc 23588 23431 74a5294a5294a520
2 get-missing-1000 ours-rustc 16878 16799 74a5294a5294a520
2 get-missing-1000 ours-rattle 13874 13765 74a5294a5294a520
2 get-missing-1000 old-rustc 18277 18128 74a5294a5294a520
2 get-missing-1000 port-rattle 9401 8742 74a5294a5294a520
2 get-u64-1000 original-rustc 15852 15794 13d82a92ab93bb90
2 get-u64-1000 ours-rustc 16038 15988 13d82a92ab93bb90
2 get-u64-1000 ours-rattle 19183 19070 13d82a92ab93bb90
2 get-u64-1000 old-rustc 16553 16479 13d82a92ab93bb90
2 get-u64-1000 port-rattle 2531 2469 13d82a92ab93bb90
2 swap-remove-1000 original-rustc 44374 42645 f43f61ed2a5ac540
2 swap-remove-1000 ours-rustc 32255 31729 f43f61ed2a5ac540
2 swap-remove-1000 ours-rattle 24229 23676 f43f61ed2a5ac540
2 swap-remove-1000 old-rustc 38214 37536 f43f61ed2a5ac540
2 swap-remove-1000 port-rattle 20061 19425 f43f61ed2a5ac540
3 insert original-rustc 32696053 25636522 9c4a611af87b7c40
3 insert ours-rustc 29897283 26914466 9c4a611af87b7c40
3 insert ours-rattle 17528358 14266214 9c4a611af87b7c40
3 insert old-rustc 27326740 21172033 9c4a611af87b7c40
3 insert port-rattle 12799325 10895712 9c4a611af87b7c40
3 insert-u64 original-rustc 14933131 12112104 1da5f2bd150203b0
3 insert-u64 ours-rustc 21806836 16512130 1da5f2bd150203b0
3 insert-u64 ours-rattle 12401297 9227042 1da5f2bd150203b0
3 insert-u64 old-rustc 22214991 16365594 1da5f2bd150203b0
3 insert-u64 port-rattle 10623688 5718511 1da5f2bd150203b0
3 get original-rustc 38316219 21036733 6ba1470bdbcea2b0
3 get ours-rustc 67420698 34009511 6ba1470bdbcea2b0
3 get ours-rattle 38534225 22577059 6ba1470bdbcea2b0
3 get old-rustc 22731786 16144566 6ba1470bdbcea2b0
3 get port-rattle 7774919 6592786 6ba1470bdbcea2b0
3 get-missing original-rustc 10940648 10066743 0000000000010e70
3 get-missing ours-rustc 20766875 10254323 0000000000010e70
3 get-missing ours-rattle 8793162 7420692 0000000000010e70
3 get-missing old-rustc 9428311 8995439 0000000000010e70
3 get-missing port-rattle 8721520 6585104 0000000000010e70
3 get-u64 original-rustc 9031745 7177576 890415b1b69176e0
3 get-u64 ours-rustc 6961892 6263912 890415b1b69176e0
3 get-u64 ours-rattle 14983188 9935390 890415b1b69176e0
3 get-u64 old-rustc 8677911 6627926 890415b1b69176e0
3 get-u64 port-rattle 2930893 2587036 890415b1b69176e0
3 count original-rustc 3812539 3696040 3762dafa57ea5520
3 count ours-rustc 3600261 3472624 3762dafa57ea5520
3 count ours-rattle 4156548 4099669 3762dafa57ea5520
3 count old-rustc 4323343 4100454 3762dafa57ea5520
3 count port-rattle 1404634 1372461 3762dafa57ea5520
3 recent-500 original-rustc 26137639 25101598 7be9a29bdf862fb0
3 recent-500 ours-rustc 13479911 13037685 7be9a29bdf862fb0
3 recent-500 ours-rattle 24346467 20949134 7be9a29bdf862fb0
3 recent-500 old-rustc 11453094 10896663 7be9a29bdf862fb0
3 recent-500 port-rattle 21943781 19546219 7be9a29bdf862fb0
3 shift-remove original-rustc 17319022 14755263 bbb12c75fb901a70
3 shift-remove ours-rustc 13315863 10330080 bbb12c75fb901a70
3 shift-remove ours-rattle 18502660 13798697 bbb12c75fb901a70
3 shift-remove old-rustc 12920273 8305607 bbb12c75fb901a70
3 shift-remove port-rattle 48011582 36253130 bbb12c75fb901a70
3 swap-remove original-rustc 18615026 14338487 a673f9d8ca8f0470
3 swap-remove ours-rustc 13586585 10966005 a673f9d8ca8f0470
3 swap-remove ours-rattle 10638637 8918487 a673f9d8ca8f0470
3 swap-remove old-rustc 20676308 17046833 a673f9d8ca8f0470
3 swap-remove port-rattle 9239863 8917837 a673f9d8ca8f0470
3 iterate original-rustc 217461 151266 301566d7b8ebefb0
3 iterate ours-rustc 129611 117811 301566d7b8ebefb0
3 iterate ours-rattle 112365 111573 301566d7b8ebefb0
3 iterate old-rustc 468068 259033 301566d7b8ebefb0
3 iterate port-rattle 316914 242480 301566d7b8ebefb0
3 insert-1000 original-rustc 45915 39995 d603c276439cac40
3 insert-1000 ours-rustc 44106 42545 d603c276439cac40
3 insert-1000 ours-rattle 33996 33350 d603c276439cac40
3 insert-1000 old-rustc 54461 47340 d603c276439cac40
3 insert-1000 port-rattle 29806 29034 d603c276439cac40
3 get-1000 original-rustc 46243 27904 8e1777f759598890
3 get-1000 ours-rustc 22632 20901 8e1777f759598890
3 get-1000 ours-rattle 18239 18159 8e1777f759598890
3 get-1000 old-rustc 21282 20940 8e1777f759598890
3 get-1000 port-rattle 11709 10884 8e1777f759598890
3 get-missing-1000 original-rustc 38084 32782 74a5294a5294a520
3 get-missing-1000 ours-rustc 16889 16778 74a5294a5294a520
3 get-missing-1000 ours-rattle 13799 13684 74a5294a5294a520
3 get-missing-1000 old-rustc 18515 17922 74a5294a5294a520
3 get-missing-1000 port-rattle 12721 9491 74a5294a5294a520
3 get-u64-1000 original-rustc 15488 15389 13d82a92ab93bb90
3 get-u64-1000 ours-rustc 16550 16505 13d82a92ab93bb90
3 get-u64-1000 ours-rattle 19131 19039 13d82a92ab93bb90
3 get-u64-1000 old-rustc 15944 15858 13d82a92ab93bb90
3 get-u64-1000 port-rattle 2426 2360 13d82a92ab93bb90
3 swap-remove-1000 original-rustc 43473 42348 f43f61ed2a5ac540
3 swap-remove-1000 ours-rustc 56908 32647 f43f61ed2a5ac540
3 swap-remove-1000 ours-rattle 25384 24264 f43f61ed2a5ac540
3 swap-remove-1000 old-rustc 42750 37547 f43f61ed2a5ac540
3 swap-remove-1000 port-rattle 22465 20418 f43f61ed2a5ac540
4 insert original-rustc 23072397 21124814 9c4a611af87b7c40
4 insert ours-rustc 36072076 24077914 9c4a611af87b7c40
4 insert ours-rattle 17642324 13925361 9c4a611af87b7c40
4 insert old-rustc 29536751 25138785 9c4a611af87b7c40
4 insert port-rattle 11321100 9540510 9c4a611af87b7c40
4 insert-u64 original-rustc 12146452 11761092 1da5f2bd150203b0
4 insert-u64 ours-rustc 12085159 11434751 1da5f2bd150203b0
4 insert-u64 ours-rattle 7542103 6990603 1da5f2bd150203b0
4 insert-u64 old-rustc 10885996 10118996 1da5f2bd150203b0
4 insert-u64 port-rattle 4307314 4071253 1da5f2bd150203b0
4 get original-rustc 15001851 11945745 6ba1470bdbcea2b0
4 get ours-rustc 18744082 11508312 6ba1470bdbcea2b0
4 get ours-rattle 26759421 16418928 6ba1470bdbcea2b0
4 get old-rustc 35178607 22803008 6ba1470bdbcea2b0
4 get port-rattle 17589804 8566698 6ba1470bdbcea2b0
4 get-missing original-rustc 13055688 9666529 0000000000010e70
4 get-missing ours-rustc 26127055 15073364 0000000000010e70
4 get-missing ours-rattle 15728027 8674833 0000000000010e70
4 get-missing old-rustc 10208492 8541482 0000000000010e70
4 get-missing port-rattle 6488116 6248097 0000000000010e70
4 get-u64 original-rustc 8125432 6903285 890415b1b69176e0
4 get-u64 ours-rustc 19223142 8801394 890415b1b69176e0
4 get-u64 ours-rattle 20857372 9369674 890415b1b69176e0
4 get-u64 old-rustc 12270638 7803373 890415b1b69176e0
4 get-u64 port-rattle 3362352 2785361 890415b1b69176e0
4 count original-rustc 4314257 3958096 3762dafa57ea5520
4 count ours-rustc 3825574 3681627 3762dafa57ea5520
4 count ours-rattle 4331464 4067495 3762dafa57ea5520
4 count old-rustc 6339075 4532136 3762dafa57ea5520
4 count port-rattle 1584667 1400745 3762dafa57ea5520
4 recent-500 original-rustc 28038135 26331410 7be9a29bdf862fb0
4 recent-500 ours-rustc 17428321 13803762 7be9a29bdf862fb0
4 recent-500 ours-rattle 20639128 19145783 7be9a29bdf862fb0
4 recent-500 old-rustc 10534958 9867504 7be9a29bdf862fb0
4 recent-500 port-rattle 23933166 18299308 7be9a29bdf862fb0
4 shift-remove original-rustc 16612379 11811222 bbb12c75fb901a70
4 shift-remove ours-rustc 16645371 11099437 bbb12c75fb901a70
4 shift-remove ours-rattle 19603129 14017562 bbb12c75fb901a70
4 shift-remove old-rustc 9657004 7514643 bbb12c75fb901a70
4 shift-remove port-rattle 56297002 38099157 bbb12c75fb901a70
4 swap-remove original-rustc 18300274 15106910 a673f9d8ca8f0470
4 swap-remove ours-rustc 15260566 12019961 a673f9d8ca8f0470
4 swap-remove ours-rattle 13065152 9817365 a673f9d8ca8f0470
4 swap-remove old-rustc 25352322 15993878 a673f9d8ca8f0470
4 swap-remove port-rattle 10088383 9128001 a673f9d8ca8f0470
4 iterate original-rustc 184538 141643 301566d7b8ebefb0
4 iterate ours-rustc 176974 142878 301566d7b8ebefb0
4 iterate ours-rattle 115587 114001 301566d7b8ebefb0
4 iterate old-rustc 276077 180133 301566d7b8ebefb0
4 iterate port-rattle 143691 140414 301566d7b8ebefb0
4 insert-1000 original-rustc 40322 39708 d603c276439cac40
4 insert-1000 ours-rustc 43378 42293 d603c276439cac40
4 insert-1000 ours-rattle 33748 33177 d603c276439cac40
4 insert-1000 old-rustc 48568 47526 d603c276439cac40
4 insert-1000 port-rattle 28400 28068 d603c276439cac40
4 get-1000 original-rustc 28810 28637 8e1777f759598890
4 get-1000 ours-rustc 21537 21438 8e1777f759598890
4 get-1000 ours-rattle 18364 18305 8e1777f759598890
4 get-1000 old-rustc 21528 21458 8e1777f759598890
4 get-1000 port-rattle 7662 7569 8e1777f759598890
4 get-missing-1000 original-rustc 23246 23118 74a5294a5294a520
4 get-missing-1000 ours-rustc 16910 16810 74a5294a5294a520
4 get-missing-1000 ours-rattle 13456 13373 74a5294a5294a520
4 get-missing-1000 old-rustc 28648 18227 74a5294a5294a520
4 get-missing-1000 port-rattle 9043 8409 74a5294a5294a520
4 get-u64-1000 original-rustc 15043 14983 13d82a92ab93bb90
4 get-u64-1000 ours-rustc 15454 15332 13d82a92ab93bb90
4 get-u64-1000 ours-rattle 18469 18395 13d82a92ab93bb90
4 get-u64-1000 old-rustc 15494 15418 13d82a92ab93bb90
4 get-u64-1000 port-rattle 2471 2334 13d82a92ab93bb90
4 swap-remove-1000 original-rustc 43471 41997 f43f61ed2a5ac540
4 swap-remove-1000 ours-rustc 34278 31109 f43f61ed2a5ac540
4 swap-remove-1000 ours-rattle 23803 23492 f43f61ed2a5ac540
4 swap-remove-1000 old-rustc 37213 36623 f43f61ed2a5ac540
4 swap-remove-1000 port-rattle 19303 18889 f43f61ed2a5ac540
5 insert original-rustc 30848922 22436142 9c4a611af87b7c40
5 insert ours-rustc 34703069 28678981 9c4a611af87b7c40
5 insert ours-rattle 20084120 16392747 9c4a611af87b7c40
5 insert old-rustc 26838887 23141643 9c4a611af87b7c40
5 insert port-rattle 11123722 9828271 9c4a611af87b7c40
5 insert-u64 original-rustc 16061924 14198854 1da5f2bd150203b0
5 insert-u64 ours-rustc 17220631 13798728 1da5f2bd150203b0
5 insert-u64 ours-rattle 11163208 7701323 1da5f2bd150203b0
5 insert-u64 old-rustc 13494485 12324412 1da5f2bd150203b0
5 insert-u64 port-rattle 6290077 4868269 1da5f2bd150203b0
5 get original-rustc 26359626 19426525 6ba1470bdbcea2b0
5 get ours-rustc 26441596 14733860 6ba1470bdbcea2b0
5 get ours-rattle 16977699 10923584 6ba1470bdbcea2b0
5 get old-rustc 37171750 15866059 6ba1470bdbcea2b0
5 get port-rattle 9444385 6940788 6ba1470bdbcea2b0
5 get-missing original-rustc 12332507 10881633 0000000000010e70
5 get-missing ours-rustc 19287498 13324713 0000000000010e70
5 get-missing ours-rattle 10512209 7801888 0000000000010e70
5 get-missing old-rustc 13176125 9947846 0000000000010e70
5 get-missing port-rattle 10472938 7229284 0000000000010e70
5 get-u64 original-rustc 10012885 6825326 890415b1b69176e0
5 get-u64 ours-rustc 9254265 6994059 890415b1b69176e0
5 get-u64 ours-rattle 8386015 7046131 890415b1b69176e0
5 get-u64 old-rustc 9716781 6399086 890415b1b69176e0
5 get-u64 port-rattle 2903628 2273791 890415b1b69176e0
5 count original-rustc 3578145 3466172 3762dafa57ea5520
5 count ours-rustc 3410755 3335617 3762dafa57ea5520
5 count ours-rattle 4005803 3928323 3762dafa57ea5520
5 count old-rustc 4158741 4025819 3762dafa57ea5520
5 count port-rattle 1406534 1376884 3762dafa57ea5520
5 recent-500 original-rustc 27868593 26893529 7be9a29bdf862fb0
5 recent-500 ours-rustc 14222641 13391790 7be9a29bdf862fb0
5 recent-500 ours-rattle 21920603 19421541 7be9a29bdf862fb0
5 recent-500 old-rustc 10223563 10073487 7be9a29bdf862fb0
5 recent-500 port-rattle 17110985 16806748 7be9a29bdf862fb0
5 shift-remove original-rustc 12414508 10535199 bbb12c75fb901a70
5 shift-remove ours-rustc 12490817 9227221 bbb12c75fb901a70
5 shift-remove ours-rattle 19231645 12503867 bbb12c75fb901a70
5 shift-remove old-rustc 10851545 7796022 bbb12c75fb901a70
5 shift-remove port-rattle 44689926 37194336 bbb12c75fb901a70
5 swap-remove original-rustc 17482976 15021806 a673f9d8ca8f0470
5 swap-remove ours-rustc 13402209 10506714 a673f9d8ca8f0470
5 swap-remove ours-rattle 11414659 9862111 a673f9d8ca8f0470
5 swap-remove old-rustc 23538030 18325463 a673f9d8ca8f0470
5 swap-remove port-rattle 9846997 8981979 a673f9d8ca8f0470
5 iterate original-rustc 150777 129402 301566d7b8ebefb0
5 iterate ours-rustc 129644 128182 301566d7b8ebefb0
5 iterate ours-rattle 590411 352094 301566d7b8ebefb0
5 iterate old-rustc 289164 154133 301566d7b8ebefb0
5 iterate port-rattle 151681 145273 301566d7b8ebefb0
5 insert-1000 original-rustc 40458 39827 d603c276439cac40
5 insert-1000 ours-rustc 43102 42227 d603c276439cac40
5 insert-1000 ours-rattle 33894 33227 d603c276439cac40
5 insert-1000 old-rustc 48434 47053 d603c276439cac40
5 insert-1000 port-rattle 29305 28703 d603c276439cac40
5 get-1000 original-rustc 27896 27791 8e1777f759598890
5 get-1000 ours-rustc 21550 21415 8e1777f759598890
5 get-1000 ours-rattle 18023 17954 8e1777f759598890
5 get-1000 old-rustc 22123 22034 8e1777f759598890
5 get-1000 port-rattle 7857 7784 8e1777f759598890
5 get-missing-1000 original-rustc 23478 23296 74a5294a5294a520
5 get-missing-1000 ours-rustc 16980 16763 74a5294a5294a520
5 get-missing-1000 ours-rattle 14263 14147 74a5294a5294a520
5 get-missing-1000 old-rustc 18024 17820 74a5294a5294a520
5 get-missing-1000 port-rattle 9200 8794 74a5294a5294a520
5 get-u64-1000 original-rustc 15908 15849 13d82a92ab93bb90
5 get-u64-1000 ours-rustc 16374 16330 13d82a92ab93bb90
5 get-u64-1000 ours-rattle 19394 19260 13d82a92ab93bb90
5 get-u64-1000 old-rustc 16075 15952 13d82a92ab93bb90
5 get-u64-1000 port-rattle 2502 2422 13d82a92ab93bb90
5 swap-remove-1000 original-rustc 43916 42557 f43f61ed2a5ac540
5 swap-remove-1000 ours-rustc 31923 31359 f43f61ed2a5ac540
5 swap-remove-1000 ours-rattle 25199 24644 f43f61ed2a5ac540
5 swap-remove-1000 old-rustc 38503 36953 f43f61ed2a5ac540
5 swap-remove-1000 port-rattle 20780 19959 f43f61ed2a5ac540
6 insert original-rustc 23921468 20777560 9c4a611af87b7c40
6 insert ours-rustc 29869399 23940609 9c4a611af87b7c40
6 insert ours-rattle 23535825 15759089 9c4a611af87b7c40
6 insert old-rustc 27165001 21852029 9c4a611af87b7c40
6 insert port-rattle 14878449 12178912 9c4a611af87b7c40
6 insert-u64 original-rustc 16810249 14114526 1da5f2bd150203b0
6 insert-u64 ours-rustc 16453158 14103984 1da5f2bd150203b0
6 insert-u64 ours-rattle 9149081 8143390 1da5f2bd150203b0
6 insert-u64 old-rustc 12975651 12197085 1da5f2bd150203b0
6 insert-u64 port-rattle 4600948 4458737 1da5f2bd150203b0
6 get original-rustc 19191785 16399297 6ba1470bdbcea2b0
6 get ours-rustc 21684426 17005696 6ba1470bdbcea2b0
6 get ours-rattle 23218763 13308805 6ba1470bdbcea2b0
6 get old-rustc 20158128 14052787 6ba1470bdbcea2b0
6 get port-rattle 6782623 5393863 6ba1470bdbcea2b0
6 get-missing original-rustc 10979503 9477861 0000000000010e70
6 get-missing ours-rustc 15281525 9189614 0000000000010e70
6 get-missing ours-rattle 7004097 6463792 0000000000010e70
6 get-missing old-rustc 8418116 8099627 0000000000010e70
6 get-missing port-rattle 6247379 6033031 0000000000010e70
6 get-u64 original-rustc 7119557 5740851 890415b1b69176e0
6 get-u64 ours-rustc 5846288 5691220 890415b1b69176e0
6 get-u64 ours-rattle 9814885 7330261 890415b1b69176e0
6 get-u64 old-rustc 5793813 5526034 890415b1b69176e0
6 get-u64 port-rattle 2196941 2133760 890415b1b69176e0
6 count original-rustc 3384453 3162827 3762dafa57ea5520
6 count ours-rustc 3080227 3030821 3762dafa57ea5520
6 count ours-rattle 3677944 3510142 3762dafa57ea5520
6 count old-rustc 4706032 3910059 3762dafa57ea5520
6 count port-rattle 1326761 1314628 3762dafa57ea5520
6 recent-500 original-rustc 30490142 25973298 7be9a29bdf862fb0
6 recent-500 ours-rustc 13899269 13772472 7be9a29bdf862fb0
6 recent-500 ours-rattle 20551727 19346356 7be9a29bdf862fb0
6 recent-500 old-rustc 10122372 10037431 7be9a29bdf862fb0
6 recent-500 port-rattle 17674488 16621456 7be9a29bdf862fb0
6 shift-remove original-rustc 13381087 11250937 bbb12c75fb901a70
6 shift-remove ours-rustc 11308331 9163644 bbb12c75fb901a70
6 shift-remove ours-rattle 20387801 15857755 bbb12c75fb901a70
6 shift-remove old-rustc 9132451 6541565 bbb12c75fb901a70
6 shift-remove port-rattle 40108108 35014749 bbb12c75fb901a70
6 swap-remove original-rustc 17379473 15517750 a673f9d8ca8f0470
6 swap-remove ours-rustc 13316664 11086920 a673f9d8ca8f0470
6 swap-remove ours-rattle 11511670 10123778 a673f9d8ca8f0470
6 swap-remove old-rustc 20676519 15412977 a673f9d8ca8f0470
6 swap-remove port-rattle 9629861 8788444 a673f9d8ca8f0470
6 iterate original-rustc 165915 147904 301566d7b8ebefb0
6 iterate ours-rustc 113775 109960 301566d7b8ebefb0
6 iterate ours-rattle 381995 181452 301566d7b8ebefb0
6 iterate old-rustc 129005 127961 301566d7b8ebefb0
6 iterate port-rattle 217528 166874 301566d7b8ebefb0
6 insert-1000 original-rustc 41004 39857 d603c276439cac40
6 insert-1000 ours-rustc 43741 42527 d603c276439cac40
6 insert-1000 ours-rattle 33996 33678 d603c276439cac40
6 insert-1000 old-rustc 47884 46970 d603c276439cac40
6 insert-1000 port-rattle 28949 28062 d603c276439cac40
6 get-1000 original-rustc 28885 28741 8e1777f759598890
6 get-1000 ours-rustc 21849 21758 8e1777f759598890
6 get-1000 ours-rattle 17960 17875 8e1777f759598890
6 get-1000 old-rustc 21638 21531 8e1777f759598890
6 get-1000 port-rattle 7698 7479 8e1777f759598890
6 get-missing-1000 original-rustc 24113 23933 74a5294a5294a520
6 get-missing-1000 ours-rustc 16836 16792 74a5294a5294a520
6 get-missing-1000 ours-rattle 13805 13753 74a5294a5294a520
6 get-missing-1000 old-rustc 18646 18305 74a5294a5294a520
6 get-missing-1000 port-rattle 9412 8873 74a5294a5294a520
6 get-u64-1000 original-rustc 16006 15907 13d82a92ab93bb90
6 get-u64-1000 ours-rustc 16029 15993 13d82a92ab93bb90
6 get-u64-1000 ours-rattle 19244 19197 13d82a92ab93bb90
6 get-u64-1000 old-rustc 16689 16604 13d82a92ab93bb90
6 get-u64-1000 port-rattle 2512 2418 13d82a92ab93bb90
6 swap-remove-1000 original-rustc 43901 42846 f43f61ed2a5ac540
6 swap-remove-1000 ours-rustc 32350 31920 f43f61ed2a5ac540
6 swap-remove-1000 ours-rattle 24687 24190 f43f61ed2a5ac540
6 swap-remove-1000 old-rustc 37958 37141 f43f61ed2a5ac540
6 swap-remove-1000 port-rattle 20657 19885 f43f61ed2a5ac540
7 insert original-rustc 25669853 21536998 9c4a611af87b7c40
7 insert ours-rustc 27124655 23020279 9c4a611af87b7c40
7 insert ours-rattle 14683333 13812859 9c4a611af87b7c40
7 insert old-rustc 25936315 20756203 9c4a611af87b7c40
7 insert port-rattle 12336448 9686157 9c4a611af87b7c40
7 insert-u64 original-rustc 16396558 13252877 1da5f2bd150203b0
7 insert-u64 ours-rustc 23993916 19513815 1da5f2bd150203b0
7 insert-u64 ours-rattle 11266041 8987186 1da5f2bd150203b0
7 insert-u64 old-rustc 13076705 11814017 1da5f2bd150203b0
7 insert-u64 port-rattle 5563850 4997935 1da5f2bd150203b0
7 get original-rustc 29932378 21818320 6ba1470bdbcea2b0
7 get ours-rustc 36540726 24167321 6ba1470bdbcea2b0
7 get ours-rattle 32653498 19356936 6ba1470bdbcea2b0
7 get old-rustc 22040036 14948728 6ba1470bdbcea2b0
7 get port-rattle 6594827 5555287 6ba1470bdbcea2b0
7 get-missing original-rustc 10742879 9867929 0000000000010e70
7 get-missing ours-rustc 11682754 9106664 0000000000010e70
7 get-missing ours-rattle 9714887 7517106 0000000000010e70
7 get-missing old-rustc 9090027 8860175 0000000000010e70
7 get-missing port-rattle 6589085 6464747 0000000000010e70
7 get-u64 original-rustc 10300685 6547647 890415b1b69176e0
7 get-u64 ours-rustc 10614169 7306933 890415b1b69176e0
7 get-u64 ours-rattle 25843903 15623664 890415b1b69176e0
7 get-u64 old-rustc 10179579 6591665 890415b1b69176e0
7 get-u64 port-rattle 3525046 2367093 890415b1b69176e0
7 count original-rustc 3602143 3438693 3762dafa57ea5520
7 count ours-rustc 4746620 3292125 3762dafa57ea5520
7 count ours-rattle 3940766 3719296 3762dafa57ea5520
7 count old-rustc 4076848 3849938 3762dafa57ea5520
7 count port-rattle 1363426 1327471 3762dafa57ea5520
7 recent-500 original-rustc 32762782 28053340 7be9a29bdf862fb0
7 recent-500 ours-rustc 16171437 15499925 7be9a29bdf862fb0
7 recent-500 ours-rattle 25352821 22781920 7be9a29bdf862fb0
7 recent-500 old-rustc 13228513 12479049 7be9a29bdf862fb0
7 recent-500 port-rattle 21835830 21013609 7be9a29bdf862fb0
7 shift-remove original-rustc 17892274 14676003 bbb12c75fb901a70
7 shift-remove ours-rustc 31182342 13962887 bbb12c75fb901a70
7 shift-remove ours-rattle 24470978 16338037 bbb12c75fb901a70
7 shift-remove old-rustc 10013498 7601320 bbb12c75fb901a70
7 shift-remove port-rattle 51968628 42465951 bbb12c75fb901a70
7 swap-remove original-rustc 34225629 22959939 a673f9d8ca8f0470
7 swap-remove ours-rustc 17871389 12414492 a673f9d8ca8f0470
7 swap-remove ours-rattle 13382617 9919899 a673f9d8ca8f0470
7 swap-remove old-rustc 24129190 16148362 a673f9d8ca8f0470
7 swap-remove port-rattle 12981904 9334752 a673f9d8ca8f0470
7 iterate original-rustc 343375 282592 301566d7b8ebefb0
7 iterate ours-rustc 147055 132343 301566d7b8ebefb0
7 iterate ours-rattle 135943 126650 301566d7b8ebefb0
7 iterate old-rustc 460242 210116 301566d7b8ebefb0
7 iterate port-rattle 227722 173641 301566d7b8ebefb0
7 insert-1000 original-rustc 43202 42412 d603c276439cac40
7 insert-1000 ours-rustc 46403 44493 d603c276439cac40
7 insert-1000 ours-rattle 35781 34977 d603c276439cac40
7 insert-1000 old-rustc 51846 50030 d603c276439cac40
7 insert-1000 port-rattle 47429 33838 d603c276439cac40
7 get-1000 original-rustc 29439 29345 8e1777f759598890
7 get-1000 ours-rustc 22072 21937 8e1777f759598890
7 get-1000 ours-rattle 18825 18700 8e1777f759598890
7 get-1000 old-rustc 22378 22289 8e1777f759598890
7 get-1000 port-rattle 7819 7699 8e1777f759598890
7 get-missing-1000 original-rustc 24916 24787 74a5294a5294a520
7 get-missing-1000 ours-rustc 17627 17405 74a5294a5294a520
7 get-missing-1000 ours-rattle 14695 14595 74a5294a5294a520
7 get-missing-1000 old-rustc 19095 18907 74a5294a5294a520
7 get-missing-1000 port-rattle 9715 9359 74a5294a5294a520
7 get-u64-1000 original-rustc 16787 16721 13d82a92ab93bb90
7 get-u64-1000 ours-rustc 17062 17007 13d82a92ab93bb90
7 get-u64-1000 ours-rattle 20414 20327 13d82a92ab93bb90
7 get-u64-1000 old-rustc 16985 16894 13d82a92ab93bb90
7 get-u64-1000 port-rattle 2697 2598 13d82a92ab93bb90
7 swap-remove-1000 original-rustc 61931 61012 f43f61ed2a5ac540
7 swap-remove-1000 ours-rustc 33501 33110 f43f61ed2a5ac540
7 swap-remove-1000 ours-rattle 25996 25690 f43f61ed2a5ac540
7 swap-remove-1000 old-rustc 39855 38778 f43f61ed2a5ac540
7 swap-remove-1000 port-rattle 22870 21072 f43f61ed2a5ac540
```
