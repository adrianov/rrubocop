expect { run }.to change(Foo, :bar)
expect { run }.not_to change { Favorite.pluck(:price) }
expect { run }.to change { UploadedProductImagesArchive.deleted.count }.by(4)
expect { run }.to change { product.barcodes }.from([]).to(barcodes)
