// Command export writes the repositories data the website shows into
// static JSON files, using the same services the API used to serve them.
//
// Usage (from the api directory):
//
//	go run ./cmd/export -out ../web/assets
//
// GITHUB_USERNAME defaults to FelipeFTN. GITHUB_TOKEN is optional.
package main

import (
	"context"
	"encoding/json"
	"flag"
	"log"
	"os"
	"path/filepath"

	"github.com/FelipeFTN/my-website/config"
	"github.com/FelipeFTN/my-website/infra"
	"github.com/FelipeFTN/my-website/integrations"
	"github.com/FelipeFTN/my-website/models"
	"github.com/FelipeFTN/my-website/services"
)

// Same shape the API controllers returned
type response struct {
	Message string                      `json:"message"`
	Status  bool                        `json:"status"`
	Data    []models.RepositoryResponse `json:"data"`
}

func main() {
	out := flag.String("out", "../web/assets", "output directory")
	flag.Parse()

	cfg := new(config.Config)
	cfg.Server.Environment = "production"
	cfg.Github.Username = os.Getenv("GITHUB_USERNAME")
	if cfg.Github.Username == "" {
		cfg.Github.Username = "FelipeFTN"
	}
	if token := os.Getenv("GITHUB_TOKEN"); token != "" {
		cfg.Github.Token = "Bearer " + token
	}
	cfg.Cache.TTL = "5h"

	svc := services.New(cfg, integrations.New(cfg, infra.New(cfg)))
	ctx := context.Background()

	repos, err := svc.Website.MyRepositories(ctx)
	if err != nil {
		log.Fatalf("failed to fetch my repositories: %v", err)
	}
	collab, err := svc.Website.CollabRepositories(ctx)
	if err != nil {
		log.Fatalf("failed to fetch collab repositories: %v", err)
	}

	write(filepath.Join(*out, "repositories.json"), repos)
	write(filepath.Join(*out, "contributed_repositories.json"), collab)
}

func write(path string, repos []models.RepositoryResponse) {
	data, err := json.MarshalIndent(response{
		Message: "Repositories fetched successfully",
		Status:  true,
		Data:    repos,
	}, "", "  ")
	if err != nil {
		log.Fatal(err)
	}
	if err := os.WriteFile(path, append(data, '\n'), 0o644); err != nil {
		log.Fatal(err)
	}
	log.Printf("wrote %d repositories to %s", len(repos), path)
}
