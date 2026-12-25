ENV.fetch('X', nil)
ENV['X'] ||= y
ENV['X'] &&= y
ENV['X'] = y
!ENV['X']
if ENV['X']
  x
end
ENV['X'].nil?
ENV['X'].some_method
a || ENV['X'] || b
ENV['X'] == y
::ENV['X']
