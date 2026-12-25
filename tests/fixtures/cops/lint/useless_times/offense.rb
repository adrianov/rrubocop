0.times { something }
^^^^^^^^^^^^^^^^^^^^^ Lint/UselessTimes: Useless call to `0.times` detected.
-1.times { |i| something(i) }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/UselessTimes: Useless call to `-1.times` detected.
1.times { something }
^^^^^^^^^^^^^^^^^^^^^ Lint/UselessTimes: Useless call to `1.times` detected.
1.times(&:something)
^^^^^^^^^^^^^^^^^^^^ Lint/UselessTimes: Useless call to `1.times` detected.
1.times
^^^^^^^ Lint/UselessTimes: Useless call to `1.times` detected.
def my_method
  0.times do
  ^^^^^^^^^^ Lint/UselessTimes: Useless call to `0.times` detected.
    do_something
  end
end
1.times.reverse_each do
^^^^^^^ Lint/UselessTimes: Useless call to `1.times` detected.
  foo
end
