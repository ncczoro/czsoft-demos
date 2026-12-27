/**
 * Pieces of the wheel, words to find, and other words that count as a bonus.
 * English turns letters into words; its bonus words come from Webster's Second (1934, public domain), as shipped with BSD.
 * Vietnamese is written in syllables, so its wheel holds syllables and the words are compounds.
 */
type Raw = readonly [pieces: string, words: string, bonus: string]

const EN: readonly Raw[] = [
  ['GARDEN', 'DANGER GARDEN GRAND RANGE GRADE READ GEAR NEAR', 'ade aer age aged agen ager agre agred and anger are ared arend areng arn dae daer dag dan dang dar dare darg darn dean dear deg den dern drag drang dreg dreng ean ear earn egad end era erd erg gad gade gaen gan gander gane ganed gar gare gared garn gean ged gen gena ger gnar gra grad grane graned nae naed nag nar nard nea rad rag rage raged ran rand rane raned rang ranged rea red redan reg rend'],
  ['PLANET', 'PLANET PLANT PLATE PANEL LATE PLAN LEAN NET', 'ale alen aln alp alt ant ante ape apt ate atle ean eat elt enapt ental eta etna laet lan lane lant lap lat laten lea leant leap leapt leat lent lepa let nae nael nap nape nat nea neal neap neat nep pal pale palet palt pan pane pant pantle pat pate patel paten pea peal pean peat pelt pelta pen penal pent penta pet petal plane plat platen plea pleat tae tael taen tal tale tan tane tap tape tapen tea teal tean teap ten tepal'],
  ['STREAM', 'MASTER STREAM STEAM SMART TEAM STAR REST SEAT', 'aer aers aes ame ames amt amts are ares arm armet armets arms art arts ase asem ast aster ate ates ear ears east eat eats era eras ers eta etas mae maes mar mare mares mars mart marts mas mast mat mate mater maters mates mats meat meats mesa met meta metas metra metras mets ram rame rames ramet ramets rams ras rase rat rate rates rats rea ream reams reas remast ret rets sam same sar sare sart sat sate sea seam sear ser sera sert serta set seta sma smear stam stare stem stema stra strae stram stre tae taes tam tame tamer tamers tames tams tar tare tares tars tarse tea teams tear tears teas tera teras term terma termas terms tra tram trame trames trams tras tsar'],
  ['BRIDGE', 'BRIDGE BRIDE RIDGE BIRD RIDE GRID BIG RED', 'bed beg begird ber berg bid bide bider bier bred bredi brei brig deb deg dib die dieb dier dig dire dirge dreg drib erd erg ged ger gerb gib gibe gibed giber gid gie gied gird gride ide ire ired reb rebid redig reg rib ribe ribed rid rie ried rig'],
  ['CASTLE', 'CASTLE SCALE LEAST SALT LAST EAST CASE LACE', 'ace aces acle acles act acts aes ale alec alecs ales alt alts ase ast ate ates atle atles cal cals cast caste cat cate cates cats cel cels celt celts cest clat clats cleat cleats eat eats eclat eclats ectal ectals els elt elts esca eta etas lac laces lacet lacets lacs laet laets las lat late lates lats lea leas leat leats lest let lets sac sal sale sat sate scalt scat sceat sclate sea seal seat sec sect selt set seta setal sla slae slat slate stale steal stela tae tael taels taes tal talc talcs tale tales tals tea teal teals teas tec teca tecas tecs'],
  ['WINTER', 'WINTER WRITE WIRE WINE TWIN RENT TIRE NEW', 'inert inter ire iter nei net neti newt nit niter rein reit ret retin rewin rie rine rit rite ten tern tew tie tien tier tin tine tri trin trine twine twiner twire weir wen went wer weri wert wet win winer wint wir wit wite wren writ'],
  ['ORANGE', 'ORANGE ORGAN RANGE ANGER GEAR NEAR GONE AGO', 'aeon aer aero age agen ager agon agone agre ango angor are areng argo argon arn ean ear earn ego eoan eon era erg ergon gaen gan gane gar gare garn gean gen gena genro geo ger gnar goa goer gon goner gor gora goran gore gra grane grano groan nae nag nagor nar nea negro neo noa nog nor oar oer ogre ona onager one oner ora orage orang ore orna rag rage ran rane rang rea reg roan roe rog rogan rone'],
  ['FLOWER', 'FLOWER LOWER FLOW WOLF ROLE OWL FEW LOW', 'elf flew floe foe fole for fore forel fow fowl fowler fro froe frow frowl lew lof lore oer ore orf orle owe ower owler ref reflow rel roe row rowel wer werf woe wolfer wore wro'],
  ['ISLAND', 'ISLAND SNAIL SAIL LAND SAND SAID NAIL AID', 'aids ail ails alin alins aln alns and ands ani anil anils anis dain dains dais dal dali dalis dals dan danli danlis dans das dasi dial dials dian dians din dins dis disna lad lads lai laid laids lain lains lais lan lands lans las lid lids lin lina linas lins lis naid naids nails nais nasi nid nidal nidals nids nil nils sad sai sain sal san sial sil sin sina sinal sind sla slad slain slid'],
  ['MARKET', 'MARKET MAKER MAKE TAKE TEAM MARK RATE ARM', 'aer ake ame amt are ark armet art ate ear eat era eta kame kat kea kerat ket keta kmet kra mae mar mare mart mat mate mater meak meat merk met meta metra rake ram rame ramet rat rea reak ream ret tae taker tam tame tamer tar tare tea teak tear tera term terma tra tram trame trek'],
  ['SILVER', 'SILVER LIVER LIVE RISE EVIL VEIL SIR LIE', 'els ers evils ire ires isle lei leis lev levir levirs levs lier liers lies lire lires lis livers lives livre livres reis rel rels rev revs rie ries rile riles rive rivel rivels rives ser sie sier sil sile sire siver slive sliver sri vei veils veis veri veris vie vier viers vies vile viles vire vires virl virls vis vise vlei vleis'],
  ['TRAVEL', 'TRAVEL LATER ALERT VALET RATE REAL TALE EAR', 'aer ale alt alter are art artel arvel ate atle ave aver avert earl eat elt era eral eta laet lar larve lat late lave laver lea lear leat let lev rale rat ratel rave ravel rea rel ret rev tae tael tal taler tar tare tarve tav tave taver tea teal tear telar tera tra trave vale vare varlet vat veal vela velar vera vert vet veta'],
  ['FOREST', 'FOREST FROST STORE SOFT SORT ROSE REST TOE', 'eft efts eros ers fest fet fetor fetors fets foe foes for fore fores fors forset fort forte fortes forts foster fot fots fret frets fro froe froes fros frot frots oer oers oes oft ofter ofters ofts ore ores orf orfs ort orts ose ref refs reft refts ret rets roe roes roset rot rote rotes rots ser serf sero sert set soe sore sot stero stof stre toes tor tore tores tors torse tref trefs'],
  ['THREAD', 'THREAD HEART EARTH TRADE HEAD HEAT DATE HAT', 'ade adet aer are ared art ate ated dae daer dah dar dare dart dater dear dearth death derah derat detar dha drat drate ear eat edh era erd erth eta had hade haet hard hare hared hart hate hated hater hatred hear her herd het rad rah rat rate rated rath rathe rathed rea read red reh ret rhe rhea rhed tad tade tae taed tahr tar tare tared tea tead tear ted tera tha thar the thed tra trah tread'],
  ['CANDLE', 'CANDLE DANCE CLEAN LAND LEAD LANE DEAL CAN', 'ace aced acle acled acne acned ade ale alec aled alen aln and cad cade cal calden cand cane caned canel cel clad clan clead cled dace dae dal dale dan dean decal decan den ean ecad eland eld end lac lace laced lad lade laden lan lance lanced laned lea lean led lenad lend nace naced nae naed nael nea neal'],
  ['PIRATE', 'PIRATE PAIR TRIP RIPE PART TEAR AIR TIE', 'aer aire airt ait ape aper apert apt are arite art ate atip atrip ear eat era eria eta irate ire iter par pare pari pat pate pater pea peai pear peart peat per peri perit pert pet pia pie pier piet pir pit pita prat prate rap rapt rat rate rea reap reit rep ret retia retip ria rie rip ripa rit rita rite tae tai tap tape taper tapir tar tare tari tarie tarp tea teap tera terap terp tiar tier tip tipe tire tra trap tri tripe'],
]
const VI: readonly Raw[] = [
  ['HỌC SINH VIÊN GIÁO TRƯỜNG NHẬT', 'HỌC SINH, SINH VIÊN, HỌC VIÊN, GIÁO VIÊN, TRƯỜNG HỌC, SINH NHẬT', 'SINH HỌC, TRƯỜNG SINH, GIÁO SINH'],
  ['HOA HỒNG QUẢ TÁO ĐÀO MAI', 'HOA HỒNG, HOA ĐÀO, HOA MAI, QUẢ TÁO, QUẢ ĐÀO, HOA QUẢ', 'QUẢ HỒNG, HỒNG HOA, ĐÀO HOA, MAI HỒNG'],
  ['MÁY BAY TÍNH ẢNH SÂN CHỤP', 'MÁY BAY, MÁY TÍNH, MÁY ẢNH, SÂN BAY, CHỤP ẢNH', 'MÁY CHỤP ẢNH, SÂN MÁY BAY'],
  ['NHÀ BẾP GA SÁCH HÀNG CỬA', 'NHÀ BẾP, NHÀ GA, NHÀ SÁCH, NHÀ HÀNG, CỬA HÀNG, CỬA NHÀ', 'BẾP NHÀ, BẾP GA, HÀNG NHÀ, CỬA HÀNG SÁCH, CỬA BẾP'],
  ['NƯỚC MẮM CHANH MƯA MẮT NON', 'NƯỚC MẮM, NƯỚC CHANH, NƯỚC MƯA, NƯỚC MẮT, NƯỚC NON, NON NƯỚC', 'MƯA NON, CHANH NON, MẮM NƯỚC'],
  ['BÀN GHẾ CHÂN TAY ĂN HỌC', 'BÀN GHẾ, BÀN CHÂN, BÀN TAY, BÀN ĂN, BÀN HỌC, CHÂN TAY', 'TAY CHÂN, HỌC ĂN, ĂN HỌC, GHẾ ĂN, CHÂN BÀN, CHÂN GHẾ, TAY GHẾ, GHẾ BÀN, GHẾ HỌC'],
  ['XE ĐẠP MÁY LỬA BUÝT TẢI', 'XE ĐẠP, XE MÁY, XE LỬA, XE BUÝT, XE TẢI, ĐẠP XE', 'XE ĐẠP MÁY, MÁY XE, MÁY LỬA'],
  ['BÁNH MÌ CHƯNG BAO XÈO TÔM', 'BÁNH MÌ, BÁNH CHƯNG, BÁNH BAO, BÁNH XÈO, BÁNH TÔM, MÌ TÔM', 'BAO BÁNH, BAO MÌ'],
  ['CÁ VOI HEO MẬP VÀNG CON', 'CÁ VOI, CÁ HEO, CÁ MẬP, CÁ VÀNG, CON CÁ, CON VOI, VOI CON, HEO CON', 'CON HEO, CÁ CON, VÀNG CON, CON CÁ VOI, CON CÁ HEO, CON CÁ MẬP, CON CÁ VÀNG'],
  ['TRÁI ĐẤT TIM CÂY BÓNG NƯỚC', 'TRÁI ĐẤT, TRÁI TIM, TRÁI CÂY, TRÁI BÓNG, ĐẤT NƯỚC, BÓNG CÂY', 'CÂY TRÁI, NƯỚC TRÁI CÂY, BÓNG NƯỚC, CÂY NƯỚC, ĐẤT TRÁI'],
  ['MẶT TRỜI TRĂNG ĐẤT BIỂN MƯA', 'MẶT TRỜI, MẶT TRĂNG, MẶT ĐẤT, MẶT BIỂN, TRỜI ĐẤT, TRỜI MƯA', 'ĐẤT TRỜI, TRỜI BIỂN, MƯA TRỜI, BIỂN TRỜI, TRĂNG MƯA'],
  ['BẠN BÈ THÂN HỌC TỐT LỚP', 'BẠN BÈ, BẠN THÂN, BẠN HỌC, BẠN TỐT, LỚP HỌC, HỌC TỐT', 'THÂN BẠN, BẠN LỚP, HỌC LỚP, BẠN HỌC LỚP, THÂN TỐT'],
  ['ÂM NHẠC THANH CỤ SĨ CA', 'ÂM NHẠC, ÂM THANH, NHẠC CỤ, NHẠC SĨ, CA SĨ, CA NHẠC', 'THANH ÂM, NHẠC THANH, CA THANH, NHẠC ÂM THANH'],
  ['GIA ĐÌNH VỊ LÀNG SÂN HƯƠNG', 'GIA ĐÌNH, GIA VỊ, HƯƠNG VỊ, ĐÌNH LÀNG, SÂN ĐÌNH', 'GIA HƯƠNG, HƯƠNG ĐÌNH, SÂN ĐÌNH LÀNG, VỊ GIA, HƯƠNG LÀNG'],
  ['DU LỊCH SỬ KHÁCH HÀNH TRÌNH', 'DU LỊCH, LỊCH SỬ, DU KHÁCH, HÀNH KHÁCH, HÀNH TRÌNH, LỊCH TRÌNH', 'DU HÀNH, KHÁCH DU LỊCH, SỬ TRÌNH, TRÌNH LỊCH'],
  ['THỂ THAO DỤC GIÁO LỰC HÌNH', 'THỂ THAO, THỂ DỤC, GIÁO DỤC, THỂ LỰC, THỂ HÌNH, HÌNH THỂ', 'GIÁO DỤC THỂ THAO, GIÁO DỤC THỂ LỰC'],
]

export interface Puzzle {
  pieces: string[]
  /** Each word as the pieces it is made of. */
  words: string[][]
  bonus: Set<string>
}
export const COUNT = { en: EN.length, vi: VI.length }

export function puzzle(lang: 'vi' | 'en', level: number): Puzzle {
  const [pieces, words, bonus] = lang === 'en' ? EN[(level - 1) % EN.length]! : VI[(level - 1) % VI.length]!
  if (lang === 'en') return { pieces: [...pieces], words: words.split(' ').map((w) => [...w]), bonus: new Set(bonus.toUpperCase().split(' ')) }
  return { pieces: pieces.split(' '), words: words.split(', ').map((w) => w.split(' ')), bonus: new Set(bonus.split(', ')) }
}
