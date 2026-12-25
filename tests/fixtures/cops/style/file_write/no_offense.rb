File.write(filename, content)
File.binwrite(filename, content)
File.open(filename, 'w') { |f| f.write(*objects) }
File.open(filename, 'r').write(content)
File.open(filename, 'a').write(content)
File.open(filename, 'w')
File.open(filename).write(content)
file.open(filename, 'w').write(content)
File.open(filename, 'w') { |f| f.print(content) }
File.open(filename, 'w') { |f| f.write }
f.write(content)
