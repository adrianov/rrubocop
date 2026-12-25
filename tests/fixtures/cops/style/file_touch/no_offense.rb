FileUtils.touch(filename)
File.open(filename, 'a') { |f| f.write('x') }
File.open(filename, 'w') {}
File.open(filename) {}
File.open(filename, 'a') { f }
File.open(filename, 'r') {}
f.open(filename, 'a') {}
