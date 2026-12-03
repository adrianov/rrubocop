Album.distinct.pluck(:band_name)
Album.where(year: 1985).pluck(:band_name).uniq
customer.favourites.pluck(:color).uniq
