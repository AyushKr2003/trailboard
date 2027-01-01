# Results

Written by the bench workflow after every run.

## Bench: Trailboard 87d3adf against 5 browsers

20270101-1459 · 3 runs each, medians · each case on its own runner · [workflow run](https://github.com/AyushKr2003/trailboard/actions/runs/53155022890)

✅ No regression against earlier runs on the same CPU (not checked, no earlier run on their CPU: idle).

Not run, by design (see browsers.toml): gnome-web (video-vp9, video-av1, video-h264).

### idle

Runner: 4 × AMD EPYC 9V45 96-Core Processor, 15 GB; no earlier run on this CPU to compare with.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 537 MB | 583 MB | 1.3 | 9 | 0.21 s |  |
| falkon | Blink (Qt WebEngine) | 411 MB | 412 MB | 9.1 | 5 | 0.21 s |  |
| gnome-web | WebKit | 434 MB | 436 MB | 0.0 | 8 | 0.32 s |  |
| chrome | Blink | 438 MB | 496 MB | 0.6 | 13 | 0.34 s |  |
| brave | Blink | 504 MB | 509 MB | 0.9 | 12 | 0.32 s |  |
| firefox | Gecko | 724 MB | 793 MB | 4.7 | 9 | 0.83 s |  |

### still

Runner: 4 × AMD EPYC 9V74 80-Core Processor, 15 GB; compared with 20261127-1615-8ad3a04-46031642472.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 644 MB | 711 MB | 0.5 | 14 | 0.21 s | mem -10%, CPU +67% |
| falkon | Blink (Qt WebEngine) | 442 MB | 460 MB | 0.2 | 5 | 0.21 s |  |
| chrome | Blink | 532 MB | 589 MB | 0.3 | 18 | 0.33 s | mem -7%, CPU -25% |
| brave | Blink | 546 MB | 565 MB | 0.1 | 17 | 0.33 s |  |
| firefox | Gecko | 780 MB | 839 MB | 5.7 | 15 | 1.04 s |  |
| gnome-web | WebKit | 938 MB | 1007 MB | 0.0 | 38 | 0.43 s |  |

### video-vp9

Runner: 4 × AMD EPYC 7763 64-Core Processor, 15 GB; compared with 20261127-1615-8ad3a04-46031642472.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 618 MB | 620 MB | 138.5 | 9 | 0.32 s | mem -3%, CPU -60% |
| falkon | Blink (Qt WebEngine) | 491 MB | 496 MB | 250.4 | 5 | 0.32 s |  |
| chrome | Blink | 503 MB | 557 MB | 47.7 | 13 | 0.35 s | mem -4%, CPU -0% |
| brave | Blink | 507 MB | 511 MB | 45.4 | 12 | 0.33 s |  |
| firefox | Gecko | 787 MB | 850 MB | 55.2 | 10 | 1.15 s |  |

### video-av1

Runner: 4 × Intel(R) Xeon(R) 6975P-C, 15 GB; compared with 20261206-0735-51428c7-47623480100.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 649 MB | 652 MB | 120.1 | 9 | 0.21 s | mem +1%, CPU +10% |
| chrome | Blink | 531 MB | 588 MB | 35.2 | 12 | 0.22 s | mem +0%, CPU +6% |
| brave | Blink | 542 MB | 544 MB | 32.9 | 12 | 0.22 s | mem -1%, CPU +2% |
| falkon | Blink (Qt WebEngine) | 572 MB | 596 MB | 182.8 | 5 | 0.21 s | mem -7%, CPU +3% |
| firefox | Gecko | 829 MB | 898 MB | 48.6 | 10 | 0.83 s | mem +4%, CPU +1% |

### video-h264

Runner: 4 × Intel(R) Xeon(R) 6975P-C, 15 GB; compared with 20261206-0735-51428c7-47623480100.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 631 MB | 635 MB | 104.3 | 9 | 0.21 s | mem -0%, CPU -12% |
| falkon | Blink (Qt WebEngine) | 511 MB | 514 MB | 171.7 | 5 | 0.21 s | mem +1%, CPU -7% |
| chrome | Blink | 517 MB | 578 MB | 31.2 | 12 | 0.33 s | mem +0%, CPU -5% |
| brave | Blink | 525 MB | 532 MB | 31.6 | 12 | 0.22 s | mem -3%, CPU +1% |
| firefox | Gecko | 802 MB | 879 MB | 48.1 | 10 | 0.83 s | mem +3%, CPU +1% |

### pan

Runner: 4 × AMD EPYC 7763 64-Core Processor, 15 GB; compared with 20261129-1731-2f59cb5-46289874293.

| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |
|---|---|---|---|---|---|---|---|
| **trailboard** | Blink (CEF) | 798 MB | 803 MB | 184.4 | 14 | 0.24 s | mem +2%, CPU +4% |

## Trailboard over time (newest first)

| Run | Trailboard | idle mem / CPU | still mem / CPU | video-vp9 mem / CPU | video-av1 mem / CPU | video-h264 mem / CPU | pan mem / CPU |
|---|---|---|---|---|---|---|---|
| [20270101-1459-8](https://github.com/AyushKr2003/trailboard/actions/runs/53155022890) | `87d3adf` | 537 MB / 1.3 % | 644 MB / 0.5 % | 618 MB / 138.5 % | 649 MB / 120.1 % | 631 MB / 104.3 % | 798 MB / 184.4 % |
| [20261223-1520-4](https://github.com/AyushKr2003/trailboard/actions/runs/51366372783) | `4bc8dbe` | 533 MB / 0.3 % | 643 MB / 0.4 % | 620 MB / 130.5 % | 658 MB / 147.2 % | 633 MB / 120.3 % | 794 MB / 147.2 % |
| [20261206-0735-5](https://github.com/AyushKr2003/trailboard/actions/runs/47623480100) | `51428c7` | 532 MB / 0.4 % | 642 MB / 0.3 % | 615 MB / 126.8 % | 644 MB / 109.6 % | 632 MB / 118.7 % | 785 MB / 115.9 % |
| [20261129-1731-2](https://github.com/AyushKr2003/trailboard/actions/runs/46289874293) | `2f59cb5` | 534 MB / 0.3 % | 646 MB / 0.4 % | 608 MB / 92.7 % | 639 MB / 111.5 % | 632 MB / 139.6 % | 786 MB / 176.8 % |
| [20261129-1643-9](https://github.com/AyushKr2003/trailboard/actions/runs/46285380729) | `9922c8e` | 590 MB / 0.3 % | 709 MB / 0.3 % | 625 MB / 117.5 % | 662 MB / 104.2 % | 653 MB / 114.5 % | 806 MB / 186.6 % |
| [20261129-1634-9](https://github.com/AyushKr2003/trailboard/actions/runs/46284514629) | `98a7a41` | 589 MB / 1.3 % | 711 MB / 0.3 % | 618 MB / 124.8 % | 672 MB / 108.6 % | 649 MB / 124.1 % | 814 MB / 122.6 % |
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
