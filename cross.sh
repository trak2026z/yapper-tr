dx bundle --platform web --release
scp -r target/dx/yapper/release/web/* aahneji@192.168.0.176:~/yapper
dx bundle --target aarch64-unknown-linux-gnu --platform server --release
scp -r target/dx/yapper/release/web/* aahneji@192.168.0.176:~/yapper
