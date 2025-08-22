setcpm(60)
chord("<Am Dm F Em>").voicing().sound("piano")
let Am = n("<[0 4@3] [4 2 0@2] [~ 2@2 4] [4@2 7 3]>").scale("D:minor")
let Bm = n("<[0 2 4@2] [4 2 0@2] [~ 4 4 2] [7@2 3 4]>").scale("C:major")
let C = n("<[0 4@3] [4 0 2@2] [~ 4@2 2] [0@2 2 4]>").scale("B:minor").transpose(-12)
let Dm = n("<[0 4 2@2] [2 2 0 4] [~ 2 2 4] [4@2 7 3]>").scale("A:minor")

arrange(
  [4, stack(Am, n("<[0@4, 2@4, 4@4]@4>").scale("D:minor").room(.5).lpf(800))],
  [4, stack(Bm, n("<[0@4, 2@4, 4@4]@4>").scale("C:major").room(.5).lpf(800))],
  [4, stack(C,  n("<[0@4, 2@4, 4@4]@4>").scale("B:minor").room(.5).lpf(800).transpose(-12))],
  [4, stack(Dm, n("<[0@4, 2@4, 4@4]@4>").scale("A:minor").room(.5).lpf(800).transpose(-12))],
)
