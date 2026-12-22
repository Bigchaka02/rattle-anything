package textkit

import (
	"math/rand"
	"strconv"
	"testing"
)

func BenchmarkMix(b *testing.B) {
	rng := rand.New(rand.NewSource(7))
	letters := []rune("abcdefghijklmnopqrstuvwxyz é")
	word := func(n int) string {
		r := make([]rune, n)
		for i := range r {
			r[i] = letters[rng.Intn(len(letters))]
		}
		return string(r)
	}
	type in struct {
		n         int64
		s         string
		max       int
		spec      string
		part, tot float64
		places    int
	}
	pool := make([]in, 400)
	for i := range pool {
		a, c := rng.Intn(50), rng.Intn(50)
		pool[i] = in{rng.Int63n(1<<40) - 1<<20, word(rng.Intn(40)), rng.Intn(30) + 1,
			strconv.Itoa(a) + "-" + strconv.Itoa(a+c) + "," + strconv.Itoa(c),
			float64(rng.Intn(1000)), float64(rng.Intn(1000) + 1), rng.Intn(4)}
	}
	for i := 0; i < b.N; i++ {
		p := pool[i%len(pool)]
		Humanize(p.n)
		Abbrev(p.s, p.max)
		ParseRange(p.spec)
		Percent(p.part, p.tot, p.places)
	}
}
