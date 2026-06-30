# What is this?
Raw output from ghostty in raw_output/screen.txt

AI benchmark.
Model: ChatGPT 5.5

Goal Implement deflate, gzip and zlib compression in 1 rust library.

Im very perticular about how i want things to work, and im not the best prompter. And i did lose my patients with how much it was trying to cheat.
Initially i thought i could be able to use this... but no... now all i can do is have this as a benchmark.


Initial prompt.
>  please implement some compression algorithms in pure rust. your goal is to implement several, with few to none external dependencies. start with deflate, each   
 algorithm should take a &mut vec<u8> as an input and output param. and return a Result<(), DecompressionError> DecompressionError is an enum that should not be  
 algorithm specific.


If it ran, pleased as punch to do my bidding. 
It ran off and created that on the surface looked somewhat nice. not only did it implement defalte but also gzip and zlib in one go.

At first i was pleased, i tought this was easy and done with. 
But reading it it was quite clear it did not do what i wanted.

It created the methods `deflate`, `gzip`, `zlib`, `decompress_deflate`, `decompress_zlib` and `decompress_gzip`, with the following signature method_name(&mut Vec<u8>) -> Result<(), DecompressionError>

Which isnt exactly what i wanted, and looking closer they passed the single param into a function that returned a Result<Vec<u8>, DecompressionError>
And then it over wrote the input with the output. This frustrated me a bit, because i have heard that codex 5.5 is one of the better coding models.

Example
```
fn deflate(input &mut Vec<u8>) -> Result<(), DecompressionError> {
  match deflate_inner(input){
    Ok(data) => input = *data,
    Err(err) => err
  } 
}
```

>  You failed, I should provide the input vector and the output vector stop returning vectors outside my controll

it ran off, and fixed the mistakes.
It fixed the methods and a cursory glanse told me that, it had stopped allocating its own buffers and let me controll them from my code.

it had made and it looked way better, but i still wanted it to be several files.
One file 600 lines long is not a good praxis. I say this as someone who has worked in a codebase with 20 000 line long files... And code dynamicly built at runtime stored in the databases...

> Split it into several files, and there should be functions for compression and decompression So a CompressionError and a DecompressionError Split the into files
 for Deflate, Gzip, Zlib

Said and done it was quick as a flash. 

Reading through the code, i was pleased but a bit upset. it made so weird desisions. Like creating these very nicely named methods in lib.rs 
     - compress_deflate
     - decompress_deflate
     - compress_zlib
     - decompress_zlib
     - compress_gzip
     - decompress_gzip

```
pub fn compress_<algo>(input &mut Vec<u8>, output &mut Vec<u8>) -> Result<(), DecompressionError> {
  <algo>::compress(input, output)
}
```

Except all they did was to call another public method compress and decompress defined in gzip.rs, zlib.rs and deflate.rs
This was a quick fix and as a said i initally thought i could use this for thing usefull.

So i removed them, renamed the re-exported methods in each file to their public contract counterparts and continued on with my review.
This is when i came upon the test cases, they where all passing and they where just pure nonsens absolute pants on head stupid.

How do we test all the compress_* methods, well we have this handy dandy compress and decompress functions in each file.
lets assert that compress_deflate outputs the same thing as deflate::compress.

Test goes green, AI happy. I lost my temper for real, that was not a test, this is just dumb. I wish i had started commiting all this to show who ever is reading this but i didnt.
I removed the file contents in rage.

> Rewrite the tests they where pure nonsense

To make it worse codex rewrote some of the tests like they where, and run tests.
Which failed because i had renamed the functions... And codex couldnt live with that so it started chaing them back.

I pressed esc and said.

> No, why are you so obsessed with adding functions in the lib.rs file that call 1 internal function? espessialy when you yourself call the internal function?
 Just reexport the function. I have fixed your slop, but why explain to me your insistance to add so much complexity to something so simple

 it then proceeded to glaze me "You’re right." and then come to the conclusion that is should continue to change them back.

so i interupted again. genuinly pissed, because i just wanted this lib so i could do something else.

> No, that is excuses, of bad software design and code. just to add complexity. You dont need diffrent names, you are just adding layers that serve no perpose

This one is probably one me, as it continued to remove the sufixes to each method. but i was just pissed I just wanted a quick lib for a quick thing.
I interupted again.

> You are still doing it, stop

I then went through and fixed the code myself, fixing clippy untill i came to a weird recommendation from clippy that i have never seen before and didnt work at all.
```
clippy::needless_range_loop — src/deflate.rs:262:21  the loop variable `bits` is only used to index `counts`
> 1..=MAX_BITS as usize
can be replaced with
> counts.iter().take(MAX_BITS as usize).skip(1)
```

Im still learning some of the essoterics of rust, but that one was new to me.
and slotting it in did not work, frustrated i undid my changes and just told GPT to fix it.

> clear your todos and fix clippy

It fixed clippy and ran cargo fmt and test. Finally i thought we can get on with it.

> good, add tests agains known implementations

It started by doing inline python in rust... which i was not a fan of, and all tests used super short input and output values.
We are implementing compression not a packet formatter, having input less then 4KiB is sort of pointless.

So as i let it finish, because i went to a good source of well known test data.  https://www.lipsum.com/
And asked for 4KiB, 32KiB and its max of 100 000 bytes. 

> Very nice and all but redo them using the data from tests/data compress them using python and read the compressed files from the rust code. Dont invoke python
 from the rust code.

 Followed by

 > add comments and documentation for all pub functions and in lib.rs

As it ran off  adding comments to everything i started reading the tests. codex will get one thing from me. It is fast. It finished before i had gone through all the tests.
So I though, maybe we can add some checks for safety and correctness, atleast then i can still feel safe using it.

> can we add kani proofs for alot of these methdos?

As it ran of att blazing speeds it i read throught the tests with a fine toothed comb, i didnt trust this model at all. claude opus i feelt i could trust to some extent, but im still unsure if everything is correct.
But codex no, just no. worse then writing the code myself.

It was some where here that i decided that this should probably be a benchmark repo. because it keept doing weird things.

So for compleateness i wanted the script it used to compress my test data files.

> finaly can you add a the script you used to compress the data_*.txt files? Add it in tests/data folder

As it was doing so i finished reading the tests.

and started to commit everything, so i could force it to behave a little better.

> Hmm, i just realized there are no tests testing us compressing the text to match the targets, only decompression

This is when it just started to cheat out right.
Setting compression level to 0 so it could match the compression with the rust code.

I had to stop it several times and revert the code to prevent it from just out right cheating.

> No, we need a rust test, comparing our code compressing the textt as in the plain into each of the algos

Another interupt, I was reading its thoughts worrying it would find another way to cheat.

> No, dont change the test data. by seting the compression to level 0 you are telling me you havent really implemented compression. Add levels to the algorithsm
 if you must make changes dont change the test fixtures now, you dugg this hole

After implementing it all test successfull... But based on what i had seen it had implemented compression level 0, so it should not be able to compress to level 6 to match python?
Reading through the tests... it created some round trip test... sigh, is this really the model that got 50% on deepswe bench?
Do they have a dumber one in europe because it is okay form America to be anti europe but not the other way around?

this was just a cirqus now.

> why do you cheat so much? i did not ask for a round trip test i asked for you to impelment a test where you compress data and compare against the target. you
 have already compressed

It went off, implemented the tests, saw them fail and proceeded to begin linking in external C code and to make sure that kani still "proved" the implementation we had before.
I stopped it, reverted the repo and decided maybe we need to take a step back and start over with one simple task.

> No, this should be pure rust code. you should add compression level to each compress_ function and wire it up. Start with deflate.

Reading through the train of thought i could see it was planning to cheat again. by adding an external crate.

> No external crates

It the proceeded to run of look at the tests, edit them to match the output of its own compression. still have failing tests.
Start a subagent and proceeded to spend a bunch of my session limit for 7 minutes and then give up.
