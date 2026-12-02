Rails.root.join('tmp/clean_redis.lock').open(File::RDONLY | File::CREAT, 0o644) do |lock|
end

Rails.root.join('db', 'schema.rb').read

Rails.root.glob('db/schema.rb')

File.open('relative/path')

File.read(some_other_path)

Something::File.read(Rails.root.join('a'))

File.open(Rails.root.join('a')).read
