x.flatten.join
 ^^^^^^^^ Style/RedundantArrayFlatten: Remove the redundant `flatten`.
x.flatten(1).join
 ^^^^^^^^^^^ Style/RedundantArrayFlatten: Remove the redundant `flatten`.
x.flatten&.join
 ^^^^^^^^ Style/RedundantArrayFlatten: Remove the redundant `flatten`.
y.flatten.join(nil)
 ^^^^^^^^ Style/RedundantArrayFlatten: Remove the redundant `flatten`.
y = x.flatten.join
     ^^^^^^^^ Style/RedundantArrayFlatten: Remove the redundant `flatten`.
x.flatten(2).join
 ^^^^^^^^^^^ Style/RedundantArrayFlatten: Remove the redundant `flatten`.
x&.flatten.join
 ^^^^^^^^^ Style/RedundantArrayFlatten: Remove the redundant `flatten`.
nil.flatten.join
   ^^^^^^^^ Style/RedundantArrayFlatten: Remove the redundant `flatten`.
