caller[1]
^^^^^^^^^ Performance/Caller: Use `caller(2..2).first` instead of `caller[1]`.

caller.first
^^^^^^^^^^^^ Performance/Caller: Use `caller(1..1).first` instead of `caller.first`.

caller(2)[1]
^^^^^^^^^^^^ Performance/Caller: Use `caller(3..3).first` instead of `caller(2)[1]`.

caller(3).first
^^^^^^^^^^^^^^^ Performance/Caller: Use `caller(3..3).first` instead of `caller(3).first`.

caller_locations[1]
^^^^^^^^^^^^^^^^^^^ Performance/Caller: Use `caller_locations(2..2).first` instead of `caller_locations[1]`.

caller_locations.first
^^^^^^^^^^^^^^^^^^^^^^ Performance/Caller: Use `caller_locations(1..1).first` instead of `caller_locations.first`.

caller_locations(1)[2]
^^^^^^^^^^^^^^^^^^^^^^ Performance/Caller: Use `caller_locations(3..3).first` instead of `caller_locations(1)[2]`.
