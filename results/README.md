# Results

Written by the bench workflow after every run. Chart: <https://ayushkr2003.github.io/trailboard/>

## Bench: Trailboard 14cf405 against 5 browsers

20261129-1156 · 3 runs each, medians · each case on its own runner · [workflow run](https://github.com/AyushKr2003/trailboard/actions/runs/46259575475)

✅ No regression against earlier runs on the same CPU (not checked, no earlier run on their CPU: video-av1, video-h264).

Not run, by design (see browsers.toml): gnome-web (video-vp9, video-av1, video-h264).

### idle

Runner: 4 × Intel(R) Xeon(R) 6975P-C, 15 GB; compared with 20261127-1738-576f9ed-46043186873.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 603 MB | 605 MB | 0.2 | 9 | 0.21 s | mem +3%, CPU -75% |
| falkon | Blink (Qt WebEngine) | 411 MB | 411 MB | 10.2 | 5 | 0.21 s | mem +5%, CPU +3% |
| gnome-web | WebKit | 435 MB | 437 MB | 0.0 | 8 | 0.31 s | mem +0% |
| chrome | Blink | 440 MB | 499 MB | 0.6 | 13 | 0.22 s | mem +1%, CPU +0% |
| brave | Blink | 471 MB | 486 MB | 0.9 | 12 | 0.32 s | mem +1%, CPU +12% |
| firefox | Gecko | 741 MB | 840 MB | 4.9 | 10 | 0.83 s | mem -1%, CPU +48% |

### still

Runner: 4 × AMD EPYC 9V45 96-Core Processor, 15 GB; compared with 20261126-0418-ea5b59f-45754226156.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 713 MB | 727 MB | 0.2 | 14 | 0.21 s | mem +2%, CPU -60% |
| falkon | Blink (Qt WebEngine) | 442 MB | 453 MB | 0.1 | 5 | 0.21 s | mem +2%, CPU +0% |
| chrome | Blink | 532 MB | 590 MB | 0.3 | 18 | 0.34 s | mem -0%, CPU -25% |
| brave | Blink | 563 MB | 583 MB | 0.1 | 17 | 0.33 s | mem +0%, CPU +0% |
| firefox | Gecko | 808 MB | 937 MB | 4.5 | 16 | 0.85 s | mem -1%, CPU +41% |
| gnome-web | WebKit | 981 MB | 1143 MB | 0.1 | 38 | 0.32 s | mem -6%, CPU +0% |

### video-vp9

Runner: 4 × AMD EPYC 9V45 96-Core Processor, 15 GB; compared with 20261127-1554-a2d9617-46028826700.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 622 MB | 625 MB | 90.6 | 9 | 0.21 s | mem -1%, CPU -60% |
| chrome | Blink | 497 MB | 556 MB | 30.6 | 12 | 0.22 s | mem +0%, CPU -4% |
| falkon | Blink (Qt WebEngine) | 501 MB | 502 MB | 168.4 | 5 | 0.21 s | mem +1%, CPU -3% |
| brave | Blink | 519 MB | 527 MB | 29.6 | 12 | 0.32 s | mem -1%, CPU +0% |
| firefox | Gecko | 824 MB | 906 MB | 36.1 | 11 | 0.83 s | mem -1%, CPU -1% |

### video-av1

Runner: 4 × AMD EPYC 9V74 80-Core Processor, 15 GB; no earlier run on this CPU to compare with.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 663 MB | 665 MB | 115.4 | 9 | 0.33 s |  |
| chrome | Blink | 531 MB | 589 MB | 36.2 | 13 | 0.32 s |  |
| brave | Blink | 554 MB | 556 MB | 34.7 | 12 | 0.32 s |  |
| falkon | Blink (Qt WebEngine) | 607 MB | 624 MB | 204.9 | 5 | 0.31 s |  |
| firefox | Gecko | 863 MB | 930 MB | 46.7 | 11 | 0.94 s |  |

### video-h264

Runner: 4 × AMD EPYC 9V45 96-Core Processor, 15 GB; no earlier run on this CPU to compare with.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 649 MB | 650 MB | 100.2 | 9 | 0.21 s |  |
| falkon | Blink (Qt WebEngine) | 511 MB | 519 MB | 189.9 | 5 | 0.32 s |  |
| chrome | Blink | 527 MB | 576 MB | 34.2 | 13 | 0.33 s |  |
| brave | Blink | 542 MB | 548 MB | 33.1 | 12 | 0.32 s |  |
| firefox | Gecko | 828 MB | 899 MB | 42.6 | 11 | 0.94 s |  |

### pan

Runner: 4 × AMD EPYC 7763 64-Core Processor, 15 GB; compared with 20261127-1738-576f9ed-46043186873.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 807 MB | 813 MB | 183.6 | 14 | 0.34 s | mem -1%, CPU -46% |

## Trailboard over time (newest first)

| Run | Trailboard | idle mem / CPU | still mem / CPU | video-vp9 mem / CPU | video-av1 mem / CPU | video-h264 mem / CPU | pan mem / CPU |
|---|---|---|---|---|---|---|---|
| [20261129-1156-1](https://github.com/AyushKr2003/trailboard/actions/runs/46259575475) | `14cf405` | 603 MB / 0.2 % | 713 MB / 0.2 % | 622 MB / 90.6 % | 663 MB / 115.4 % | 649 MB / 100.2 % | 807 MB / 183.6 % |
| [20261128-0654-3](https://github.com/AyushKr2003/trailboard/actions/runs/46118301029) | `3bea198` | 598 MB / 0.2 % | 705 MB / 0.3 % | 624 MB / 223.4 % | 656 MB / 278.7 % | 646 MB / 223.5 % | 804 MB / 335.7 % |
| [20261127-1738-5](https://github.com/AyushKr2003/trailboard/actions/runs/46043186873) | `576f9ed` | 585 MB / 0.8 % | 703 MB / 0.3 % | 617 MB / 226.4 % | 649 MB / 224.0 % | 633 MB / 219.0 % | 817 MB / 342.1 % |
| [20261127-1712-7](https://github.com/AyushKr2003/trailboard/actions/runs/46039758109) | `7248406` | 594 MB / 0.9 % | 700 MB / 0.3 % | 625 MB / 220.1 % | 657 MB / 218.8 % | 652 MB / 221.2 % | 805 MB / 335.3 % |
| [20261127-1631-d](https://github.com/AyushKr2003/trailboard/actions/runs/46034126404) | `d95458b` | – | – | 624 MB / 224.0 % | – | 651 MB / 211.0 % | 795 MB / 351.2 % |
| [20261127-1615-8](https://github.com/AyushKr2003/trailboard/actions/runs/46031642472) | `8ad3a04` | – | 712 MB / 0.3 % | 639 MB / 349.4 % | – | 662 MB / 328.7 % | 822 MB / 361.4 % |
| [20261127-1554-a](https://github.com/AyushKr2003/trailboard/actions/runs/46028826700) | `a2d9617` | 583 MB / 0.2 % | 712 MB / 0.3 % | 631 MB / 228.6 % | 659 MB / 266.7 % | 644 MB / 256.8 % | 805 MB / 355.3 % |
| [20261127-1538-9](https://github.com/AyushKr2003/trailboard/actions/runs/46026446381) | `9501932` | 595 MB / 0.9 % | 703 MB / 0.2 % | – | – | 644 MB / 288.5 % | – |
| [20261127-1517-e](https://github.com/AyushKr2003/trailboard/actions/runs/46023384146) | `e6fe8cc` | 593 MB / 1.4 % | 711 MB / 0.6 % | – | – | 645 MB / 260.8 % | – |
| [20261127-1348-5](https://github.com/AyushKr2003/trailboard/actions/runs/46010069445) | `5aa154c` | 591 MB / 2.4 % | 690 MB / 0.8 % | 631 MB / 351.5 % | 654 MB / 258.9 % | 644 MB / 256.5 % | 814 MB / 348.0 % |
| [20261127-1223-5](https://github.com/AyushKr2003/trailboard/actions/runs/45998021086) | `5aa154c` | 579 MB / 3.7 % | 680 MB / 0.8 % | 623 MB / 269.9 % | 629 MB / 248.1 % | 642 MB / 248.5 % | 801 MB / 350.2 % |
| [20261127-1121-8](https://github.com/AyushKr2003/trailboard/actions/runs/45989683312) | `879f0c2` | 585 MB / 3.2 % | 704 MB / 0.7 % | 611 MB / 347.8 % | 646 MB / 332.3 % | 645 MB / 272.2 % | 812 MB / 352.6 % |
| [20261126-1507-e](https://github.com/AyushKr2003/trailboard/actions/runs/45845659696) | `e1edf21` | 574 MB / 4.7 % | 700 MB / 0.9 % | 591 MB / 366.7 % | 632 MB / 363.4 % | 631 MB / 358.9 % | 792 MB / 375.2 % |
| [20261126-0725-b](https://github.com/AyushKr2003/trailboard/actions/runs/45773585181) | `bd53a3d` | 578 MB / 4.7 % | 697 MB / 0.8 % | 619 MB / 366.2 % | 646 MB / 362.8 % | 646 MB / 364.3 % | 749 MB / 361.9 % |
| [20261126-0524-4](https://github.com/AyushKr2003/trailboard/actions/runs/45761289882) | `4c931f8` | 577 MB / 5.1 % | 699 MB / 0.6 % | 622 MB / 365.8 % | 672 MB / 376.2 % | 651 MB / 363.0 % | 746 MB / 368.2 % |
| [20261126-0418-e](https://github.com/AyushKr2003/trailboard/actions/runs/45754226156) | `ea5b59f` | 582 MB / 45.6 % | 697 MB / 0.5 % | 617 MB / 365.2 % | 648 MB / 372.2 % | 643 MB / 365.4 % | 738 MB / 358.0 % |
| [20261125-1734-e](https://github.com/AyushKr2003/trailboard/actions/runs/45665317928) | `ea5b59f` | 570 MB / 37.3 % | 684 MB / 0.6 % | 603 MB / 366.1 % | 640 MB / 364.1 % | 639 MB / 372.5 % | 742 MB / 359.7 % |
