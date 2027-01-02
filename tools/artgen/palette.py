"""Palette of the night (hand-picked) and its ramps: line + 7 shades. Light is applied in resolve.gdshader as stepped tints."""
import numpy as np, json, os
from PIL import Image
D=os.path.dirname(os.path.abspath(__file__))+'/../../godot/assets/gen/'
P=dict(K0='06060e',K1='0c0e1b',
N0='111529',N1='1a2038',N2='273049',N3='39455e',N4='526077',N5='74828f',N6='a1aba7',N7='d6d7c6',
G0='0d181d',G1='162728',G2='243a35',G3='395041',G4='576a4d',G5='848f60',
B0='2b2233',B1='4d3f4b',B2='7b685f',B3='ad9778',B4='dac79e',B5='f6ecca',
R0='26091b',R1='520d23',R2='8b1429',R3='c9242e',R4='f04c39',R5='ff9168',
M1='232f49',M2='3d536e',M3='6b899f',M4='a8c5ce',M5='e8f7f3',
U1='291820',U2='4b2a28',U3='784430',U4='a6683c',
A1='561f15',A2='9a4719',A3='da8029',A4='f9bb48',A5='ffe891',A6='fffbe2',
F1='352a3c',F2='574651',F3='816b67',F4='ae9985',F5='d8c9aa',
V1='1b1530',V2='30244a',V3='4b3866',V4='765a88',
S0='052120',S1='09473f',S2='0f8564',S3='30cc83',S4='92f4a4',S5='defed0',WW='ffffff')
names=list(P); rgb=np.array([[int(P[n][i:i+2],16) for i in (0,2,4)] for n in names],np.uint8)
R=dict(
 stone='K0 N0 N1 N2 N3 N4 N5 N6', wall='K0 K1 N0 N1 N2 N3 N4 N5', moss='K0 G0 G1 G2 G3 G4 G5 G5', statue='K0 N1 N2 N3 N4 N5 N6 N7',
 water='K0 K1 N0 N1 N2 M2 M3 M4', bone='K0 B0 B1 B2 B3 B4 B5 WW', flesh='K0 N1 F1 N3 F3 N5 N6 F5', rot='K0 G0 F1 F2 G4 F4 G5 F5',
 red='K0 R0 R1 R2 R3 R3 R4 R5', gore='K0 R0 R1 R1 R2 R3 R4 R5', steel='K0 M1 M1 M2 M3 M4 M5 WW', iron='K0 K1 N0 N1 M1 M2 M3 M4', rust='K0 U1 U1 U2 F2 U3 F3 U4', wood='K0 K1 U1 B0 U2 F2 F3 F4',
 leather='K0 K1 U1 U1 U2 U3 U4 B3', shroud='K0 V1 V1 V2 V3 V4 F4 F5', black='K0 K0 K1 K1 N0 N1 N2 N3', wax='K0 B2 B3 B4 B4 B5 B5 WW', gold='K0 U2 U3 A2 A3 A4 A5 A6',
 fire='R1 A1 A2 A2 A3 A4 A5 A6', soul='S0 S0 S1 S2 S3 S4 S5 WW', slash='R1 R2 R3 R4 R5 A5 A6 WW', ice='M1 M1 M2 M3 M4 M5 WW WW', ember='R0 R1 R2 R3 R4 A4 A5 A6',
 dust='N1 N1 N2 N3 N4 N5 N6 N7', ink='K0 K0 K0 K0 K0 K1 N0 N1', white='R1 A6 WW WW WW WW WW WW', earth='K0 K1 K1 B0 F1 F2 F3 F4', slashb='K0 V1 V2 V3 F3 F4 F5 WW', rain='N3 N3 N4 N4 N5 N5 N6 N7',
  bark='K0 K1 N0 B0 F1 F2 F3 F4', glassb='K0 N1 M1 M2 M2 M3 M4 M5',
 bronze='K0 G0 G1 G2 G3 U4 G5 B4', capeb='K0 R0 R0 R0 R1 R1 R2 R3',
 # names the sprite sheet asks for
 grass='K0 G0 G1 G2 G3 G4 G5 G5', heather='K0 V1 V1 V2 V3 V4 V4 F4', wheat='K0 G1 G2 G3 G4 G5 G5 F5', slate='K0 K1 N0 N1 N2 N3 N4 N5', orange='K0 A1 A1 A2 A3 A4 A5 A6', foam='N3 N3 N4 N5 N6 N7 WW WW', cape='K0 R0 R0 R1 R2 R3 R3 R4',
 # new ones go at the END: ids are baked into the meshes (build.sh rebuilds them all)
 linen='K0 K1 N0 B0 F1 F2 B2 F4')
# ramps given directly as colours (line + 7 shades); shared by all areas
X=dict(
 straw='4a2b26 7c4d2c a87434 cc9a3e e6bd55 f6d97c ffeda8 fffbdd', leafred='33101f 5c1826 8a2430 b73a2e dc5c30 f08a3e fbb85a ffe08e', leafgold='3a2320 6a4026 97622a c48a30 e6b040 f7d05c ffe98e fffbd0',
 stubble='3a2326 6a4230 8f6034 b5843c d2a54a e8c463 f7dd8b fff2bf', wicker='23141c 432728 684030 8d5f3a b28449 d3aa61 edcf88 fff0c0', apple='3a0f1c 6c1722 a0262a cf3f30 e8663a f49b4c fcd06c fff0b0',
 must='2b1618 4e2a1c 7a4420 a86527 cf8b33 ecb64c fadb80 fff5c8', char='0c080c 1a1216 2a1e20 3b2b2a 4e3a34 665048 84705f a89680', rook='0a0a14 12131f 1c2033 2a3049 3e4a66 5c6e88 8a9cae c4d0d4',
 sack='2a1c22 4a3533 6e5344 937459 b69a74 d3bc92 ecdcb4 fffbe0', plumcloth='1c0f22 2f1a35 47284a 613860 7e4f76 9f6f8c c49aa6 e8cdc8', blueblack='0b0d18 141a2c 1f2a42 2f3f5c 45597a 647c98 90a8b8 c8d8d8',
 # Saltmere: the sky as water shows it (deep to pearl), sand, weed, shells, the drowned
 sky='262440 3d3a5e 5e567f 8a789c b993a6 e0b0ac f4d2c0 fff2e2', sand='2a2030 4a3a48 6c5560 8c7276 ab8c86 c6a89a dfc6b4 f4e4d2', weed='0c1618 162a2a 24403a 3a5a46 587a56 82985f b4b884 e2e0b4',
 shell='3a2a38 6a5060 967a80 c0a49c dec8b4 f0e2cc fbf4e4 ffffff', drown='0e121c 1a2634 2a3e4e 40606e 608690 88acae b6ccc4 e4ece0',
 # people: light to brown, brown to dark; warm in every light
 skin='3a1f22 7a4236 a9664c cf8a66 e8ab84 f5c9a4 fce2c6 fff3e2', skind='1e1012 3c2019 5a3224 794732 9a6143 ba7f5a d6a27c edc9a4',
 # by day: leaves of many years, a ploughed field, chalk
 mould='1a1418 2c2022 42302a 5a4433 755b3f 8f744d ac9262 cbb486', furrow='1e1218 33201f 4a2f28 644134 7f5643 9a6f55 b88d6d d6b18f', chalk='4a4850 6b6868 8d8880 aea897 cbc4ac e0dac2 f0ecd8 fffbe8')
# the same places by day: only what the ground, plants, water and stone are made of changes; figures keep their colours
DAY=dict(
 stone='2a1f2b 4a4150 6b6068 8d8178 ad9f88 cbbd9c e6dab4 fbf3d2', wall='261b27 41374a 5c5160 7a6e70 9a8c7d bba98d d9c9a4 f4e9c4', moss='1a2620 24382c 35523a 557038 7e8c3a aaa646 d2bf5a efdc86', grass='1d2a22 2a4030 44602f 6d7c33 98933a c2a845 e0c35c f6e08c',
 earth='2b1a22 4a2c2c 6c4334 8f5f41 b07f52 cda069 e5c48c f7e4b6', water='1f2c46 2c4768 3c6a8c 5490a8 7ab4bc a6d3cc d4ece0 ffffff', bark='1c1220 2e1f2e 45303a 5f4647 7c6054 9b7d66 bfa080 e2c9a2', wood='24151e 412736 5f3b37 815440 a2734f c09567 dcba88 f4deb2',
 iron='16121e 262433 3a3a4c 525669 6f7788 949fa8 bfc8c4 eef2e2', heather='2c1a34 4a2a4e 6a3c66 8c547c ae7490 cf9ba4 e8c4bc fbe8da', dust='5a4440 6f5648 866a55 9d8064 b59876 cbb08a dfc9a0 f3e2bc', rain='6d7c33 98933a c2a845 c2a845 e0c35c e0c35c f6e08c fff6cf')
# before sunrise: no sun, a pale rose light from everywhere; stone is black and wet
DAWN=dict(
 stone='0b0a12 15141f 211f30 302e44 454259 645d74 978696 dcbab4', wall='0c0b14 181623 262336 38344c 4e4862 6e637a 9d8896 d8b8b2', moss='0c1618 16282a 233c38 385444 547050 7e8c62 aaa87c d8cca4', grass='0c1618 1a2e2e 2c463e 446048 66805a 929c68 bcb688 e4dcb0',
 earth='241c2a 3c2e3c 57434e 745c62 947876 b2968a cdb4a0 e8d4be', water='262440 3d3a5e 5e567f 8a789c b993a6 e0b0ac f4d2c0 fff2e2', bark='14101c 221c2c 352c3c 4c4050 675a64 887878 ac9a92 d4c0b0', wood='17111d 2a2030 41323f 5b4852 786368 988280 b8a496 dcc8b4',
 iron='100e18 1c1b2a 2c2b3e 424257 5e6074 82849a b0aeb8 e6dcd8', dust='7a6678 8f7a88 a68f98 bca5a8 cfbab6 dfcdc4 ecdfd2 f8f0e4', rain='8a789c b993a6 e0b0ac e0b0ac f4d2c0 f4d2c0 fff2e2 fff2e2')
hexs=lambda q:[[int(c[i:i+2],16) for i in (0,2,4)] for c in q.split()]
ramps=list(R)+list(X); json.dump({n:i for i,n in enumerate(ramps)},open(D+'ramps.json','w')); assert len(ramps)<=128
# on a field of straw the straw folk have to stand out: the field is browner and cooler than they are
DAY['stubble']='2e2230 4a3440 65493f 82623f 9f8050 bb9d63 d3ba80 eadbae'
base={n:[rgb[names.index(c)] for c in R[n].split()] for n in R}|{n:hexs(X[n]) for n in X}
# among the books: no sky, so the shade is brown and not blue; stone is the colour of dust
BOOKS=dict(
 statue='0e0b0c 221b1c 352c2b 4b403c 675a52 86776b ab9c8b d6c9b2',
 wood='0c0809 170f0f 271818 3b2521 54372b 75503a 9a7152 c49a72',bark='0c0809 181110 271b19 3b2b26 554037 74594a 957864 bfa387',earth='0c0809 150e0e 211716 32241f 4a382e 6a5342 8c715a b39a7c',leather='0c0809 1a0f0d 2c1713 43211a 603123 824631 a66446 cf9a72',
 stone='0e0b0c 1b1516 2b2323 40363 5a4c46 77675d 98877a bcae9e'.replace('40363 ','403633 '),wall='0e0b0c 161112 221b1c 332a2a 4a3e3b 65564f 84736a a89a8d',plumcloth='140c12 24151f 3a2232 543247 70485e 8f657a b08c9a d3b9bf')
# under the abbey: wet stone that has never seen the sky. Its shade is the black of a pond, its light the colour of tallow
CELLAR=dict(
 stone='0a0e0e 141b19 1f2825 2d3731 414a3f 5d6152 817f6a ada588',statue='0a0e0e 1c2421 2b342f 3f4840 5b6051 7c7a65 a39b80 d3c7a2',wall='0a0e0e 0f1514 18201d 242d29 353f37 4d5547 6c6c5a 918b73',dust='1c2421 232c28 333c36 4b5347 6a6d5b 8f8a73 b6ac8e dccfab',
 earth='0b0d0c 120f0e 1d1714 2c231d 40342a 5c4a3a 7e6850 a58c6c',wood='0c0908 180e0d 2a1715 42231f 5f3229 824a38 a66f50 cc9f7a',bark='0b0d0c 14110f 211a16 32271f 48392c 63503d 867055 ae9676',
 bone='0c0d0c 29261f 48433a 74694f a8977a d8c89f f5ebcb ffffff',moss='0a0f0d 11201a 1c3127 2d4636 47603f 687a49 909a5c b9b77a',water='060a0c 0a1113 101b1d 182729 263c3c 40605a 72918a b0c9b4')
for file,over in (('ramps',{}),('ramps_day',DAY),('ramps_dawn',DAWN),('ramps_books',BOOKS),('ramps_cellar',CELLAR)):
    im=np.zeros((128,8,3),np.uint8)
    for i,n in enumerate(ramps): im[i]=hexs(over[n]) if n in over else base[n]
    Image.fromarray(im).save(D+f'tex/{file}.kpng','PNG')
print(len(names),'colours',len(ramps),'ramps')
