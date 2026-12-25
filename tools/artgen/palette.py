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
ramps=list(R); json.dump({n:i for i,n in enumerate(ramps)},open(D+'ramps.json','w'))
im=np.zeros((64,8,3),np.uint8)
for i,n in enumerate(ramps):
    for k,c in enumerate(R[n].split()): im[i,k]=rgb[names.index(c)]
Image.fromarray(im).save(D+'tex/ramps.kpng','PNG'); print(len(names),'colours',len(ramps),'ramps')
