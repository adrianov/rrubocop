users.map { |u| u.name }
users.map { |u| u[:k].to_s }
users.map { |u| u[/na(me)/] }
users.map { |h, k| h[k] }
users.map { |u| u[:k][:j] }
users.map { |u| u[u] }
users.map { u[:k] }
users.pluck(:k)
posts.each { |post| post[:title] }
users.each { users.map { |u| u[:k] } }
