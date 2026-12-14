include std/Output.MC;

fn main() {
    std/Output::Print printer;
	int y = 0;
	y = y + 1;
        for(int x = 0, x < 5, x += 1) {
    		printer::intiger(x);
	}
}
# expect: 0
# expect: 1
# expect: 2
# expect: 3
# expect: 4
