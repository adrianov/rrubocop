args = []
args = args.concat(other)
     ^ Style/RedundantSelfAssignment: Redundant self assignment detected. Method `concat` modifies its receiver in place.

list = []
list = list.push(item)
     ^ Style/RedundantSelfAssignment: Redundant self assignment detected. Method `push` modifies its receiver in place.

item = []
item.attr = item.attr.concat(value)
          ^ Style/RedundantSelfAssignment: Redundant self assignment detected. Method `concat` modifies its receiver in place.
