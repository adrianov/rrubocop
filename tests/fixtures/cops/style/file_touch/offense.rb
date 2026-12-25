File.open(filename, 'a') {}
^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileTouch: Use `FileUtils.touch(filename)` instead of `File.open` in append mode with empty block.
File.open(filename, 'a+') {}
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileTouch: Use `FileUtils.touch(filename)` instead of `File.open` in append mode with empty block.
File.open(filename, 'ab') do
^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileTouch: Use `FileUtils.touch(filename)` instead of `File.open` in append mode with empty block.
end
File.open(filename, 'a+t') { }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileTouch: Use `FileUtils.touch(filename)` instead of `File.open` in append mode with empty block.
