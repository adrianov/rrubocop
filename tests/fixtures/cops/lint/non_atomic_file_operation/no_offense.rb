FileUtils.mkdir_p(path)
FileUtils.rm_f(path)
File.delete(x)
unless Dir.empty?(path)
  FileUtils.mkdir_p(path)
end
if File.exist?(path)
  FileUtils.rm_f(path)
else
  FileUtils.mkdir_p(path)
end
FileUtils.rm(dir, force: false)
unless File.exist?(a) || verbose
  FileUtils.rm(a)
end
File.exist?(path)
x ? FileUtils.rm(x) : nil
if File.exist?(a) && other
  FileUtils.rm(a)
end
FileUtils.remove(dir) if other_condition(dir)
