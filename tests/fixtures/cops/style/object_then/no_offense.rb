obj.then { |x| x.do_something }
obj.then(&:do_something)
obj&.then(&:x)
then_self = 1
obj.map { |x| x }
